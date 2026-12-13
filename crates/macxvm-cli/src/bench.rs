// MacXVM - streaming performance and soak measurement (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use macxvm_backend::{Paths, VmPaths};
use macxvm_daemon::protocol::{ControlClient, FrameClient};
use serde::Serialize;

const FPS_GATE: f64 = 55.0;
const LATENCY_GATE_MS: f64 = 50.0;

#[derive(Debug, Clone, Serialize)]
pub struct Measurement {
    pub vm: String,
    pub requested_seconds: u64,
    pub elapsed_seconds: f64,
    pub frames: u64,
    pub fps: f64,
    pub max_gap_ms: u64,
    pub latency_samples: usize,
    pub median_latency_ms: Option<f64>,
}

impl Measurement {
    pub fn fps_ok(&self) -> bool {
        self.fps >= FPS_GATE
    }

    pub fn latency_ok(&self) -> bool {
        self.median_latency_ms
            .is_some_and(|ms| ms <= LATENCY_GATE_MS)
    }
}

pub fn measure(name: &str, seconds: u64) -> Result<Measurement> {
    if seconds == 0 {
        anyhow::bail!("measurement seconds must be positive");
    }
    let vm = VmPaths::discover(name)?;
    if !vm.is_running() {
        anyhow::bail!("{name} is not running");
    }
    let mut control = ControlClient::connect(&vm.daemon_control)
        .with_context(|| format!("{name}: daemon is not running; start it first"))?;
    control.ping()?;
    let (frame_tx, frame_rx) = channel::<Instant>();
    let frames_path = vm.daemon_frames.clone();
    std::thread::spawn(move || {
        if let Ok(mut frames) = FrameClient::connect(&frames_path) {
            while frames.read_frame().is_ok() {
                let _ = frame_tx.send(Instant::now());
            }
        }
    });

    let start = Instant::now();
    let deadline = start + Duration::from_secs(seconds);
    let mut times = Vec::new();
    let mut last_input = Instant::now() - Duration::from_secs(1);
    let mut latencies = Vec::new();
    let mut last_latency = None;
    while Instant::now() < deadline {
        if last_input.elapsed() >= Duration::from_millis(500) {
            control.input(macxvm_qmp::input::pointer_abs((0x3fff, 0x3fff)))?;
            last_input = Instant::now();
        }
        if let Ok(at) = frame_rx.recv_timeout(Duration::from_millis(100)) {
            times.push(at);
        }
        if let Ok(Some(us)) = control.latency() {
            if Some(us) != last_latency {
                latencies.push(us);
                last_latency = Some(us);
            }
        }
    }
    let end = Instant::now();
    let elapsed = end.duration_since(start).as_secs_f64();
    let mut points: Vec<Instant> = Vec::with_capacity(times.len() + 2);
    points.push(start);
    points.extend(times.iter().copied());
    points.push(end);
    let max_gap = points
        .windows(2)
        .map(|pair| pair[1].duration_since(pair[0]))
        .max()
        .unwrap_or_default();
    latencies.sort_unstable();
    let median_latency_ms = latencies
        .get(latencies.len() / 2)
        .map(|us| *us as f64 / 1000.0);
    Ok(Measurement {
        vm: name.to_string(),
        requested_seconds: seconds,
        elapsed_seconds: elapsed,
        frames: times.len() as u64,
        fps: times.len() as f64 / elapsed.max(0.001),
        max_gap_ms: max_gap.as_millis().min(u128::from(u64::MAX)) as u64,
        latency_samples: latencies.len(),
        median_latency_ms,
    })
}

pub fn run(name: &str, seconds: u64, json: bool) -> Result<bool> {
    let measurement = measure(name, seconds)?;
    print_measurement(&measurement, json)?;
    Ok(true)
}

pub fn soak(name: &str, minutes: f64, json: bool) -> Result<bool> {
    if minutes <= 0.0 {
        anyhow::bail!("soak minutes must be positive");
    }
    let seconds = (minutes * 60.0).ceil().max(1.0) as u64;
    let measurement = measure(name, seconds)?;
    let paths = Paths::discover()?;
    let dir = paths.soak_dir();
    std::fs::create_dir_all(&dir)?;
    let stamp = macxvm_backend::unix_now();
    let report = dir.join(format!("{name}-{stamp}.json"));
    std::fs::write(&report, serde_json::to_vec_pretty(&measurement)?)?;
    print_measurement(&measurement, json)?;
    println!("soak report: {}", report.display());
    Ok(true)
}

fn print_measurement(measurement: &Measurement, json: bool) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(measurement)?);
    } else {
        println!("vm: {}", measurement.vm);
        println!("elapsed: {:.1}s", measurement.elapsed_seconds);
        println!(
            "frames: {} ({:.1} fps)",
            measurement.frames, measurement.fps
        );
        println!("max gap: {} ms", measurement.max_gap_ms);
        match measurement.median_latency_ms {
            Some(ms) => println!(
                "input-to-frame median: {:.1} ms ({} samples)",
                ms, measurement.latency_samples
            ),
            None => println!("input-to-frame median: no frame followed an input"),
        }
        println!(
            "fps gate (>={FPS_GATE:.0}): {}; latency gate (<={LATENCY_GATE_MS:.0} ms): {}",
            if measurement.fps_ok() { "pass" } else { "fail" },
            if measurement.latency_ok() {
                "pass"
            } else {
                "fail"
            }
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds_match_the_acceptance_gates() {
        let mut measurement = Measurement {
            vm: "mac".into(),
            requested_seconds: 10,
            elapsed_seconds: 10.0,
            frames: 600,
            fps: 60.0,
            max_gap_ms: 40,
            latency_samples: 3,
            median_latency_ms: Some(35.0),
        };
        assert!(measurement.fps_ok());
        assert!(measurement.latency_ok());
        measurement.fps = 40.0;
        measurement.median_latency_ms = Some(80.0);
        assert!(!measurement.fps_ok());
        assert!(!measurement.latency_ok());
    }
}
