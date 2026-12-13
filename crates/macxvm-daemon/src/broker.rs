// MacXVM - per-VM socket broker (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::fs;
use std::io::BufReader;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use macxvm_guest::ssh::SshTarget;
use macxvm_qmp::QmpClient;
use macxvm_vnc::VncClient;
use serde_json::{json, Value};

use crate::protocol::{arg, command, read_json, write_frame, write_json, Frame, Request, Response};

#[derive(Default)]
struct Timing {
    input_at: Mutex<Option<Instant>>,
    last_us: Mutex<Option<u64>>,
}

impl Timing {
    fn mark_input(&self) {
        *self.input_at.lock().unwrap() = Some(Instant::now());
    }

    fn frame(&self) {
        if let Some(at) = self.input_at.lock().unwrap().take() {
            let us = at.elapsed().as_micros().min(u128::from(u64::MAX)) as u64;
            *self.last_us.lock().unwrap() = Some(us);
        }
    }

    fn last(&self) -> Option<u64> {
        *self.last_us.lock().unwrap()
    }
}

pub struct BrokerConfig {
    pub vm: String,
    pub control_socket: PathBuf,
    pub frames_socket: PathBuf,
    pub pidfile: PathBuf,
    pub qmp_socket: PathBuf,
    pub vnc_socket: PathBuf,
    pub ssh: SshTarget,
}

pub fn run(config: BrokerConfig) -> Result<(), String> {
    let stop = Arc::new(AtomicBool::new(false));
    for socket in [&config.control_socket, &config.frames_socket] {
        if let Some(parent) = socket.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
        }
        let _ = fs::remove_file(socket);
    }
    let control = bind_private(&config.control_socket)?;
    let frames = bind_private(&config.frames_socket)?;
    fs::write(&config.pidfile, std::process::id().to_string())
        .map_err(|e| format!("pidfile: {e}"))?;
    let _guard = SocketGuard {
        control: config.control_socket.clone(),
        frames: config.frames_socket.clone(),
        pid: config.pidfile.clone(),
    };

    let mut qmp = macxvm_qmp::connect_unix(&config.qmp_socket)
        .map_err(|e| format!("QMP {}: {e}", config.qmp_socket.display()))?;
    qmp.handshake().map_err(|e| format!("QMP handshake: {e}"))?;
    let qmp = Arc::new(Mutex::new(QmpState {
        client: qmp,
        path: config.qmp_socket.clone(),
    }));
    let ssh = config.ssh.clone();
    let hub: Arc<Mutex<Vec<SyncSender<Frame>>>> = Arc::new(Mutex::new(Vec::new()));
    let timing = Arc::new(Timing::default());
    let frame_size: Arc<Mutex<Option<(u32, u32)>>> = Arc::new(Mutex::new(None));

    start_vnc(
        config.vnc_socket.clone(),
        hub.clone(),
        frame_size.clone(),
        stop.clone(),
        timing.clone(),
    );
    start_screendump(
        qmp.clone(),
        hub.clone(),
        frame_size.clone(),
        stop.clone(),
        timing.clone(),
    );
    start_control(control, qmp, ssh, stop.clone(), timing, frame_size);
    start_frames(frames, hub);
    crate::dbus::start(config.control_socket.clone(), stop.clone());

    eprintln!(
        "macxvm-daemon: {} on {} / {}",
        config.vm,
        config.control_socket.display(),
        config.frames_socket.display()
    );
    while !stop.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(200));
    }
    Ok(())
}

fn bind_private(path: &Path) -> Result<UnixListener, String> {
    let listener = UnixListener::bind(path).map_err(|e| format!("bind {}: {e}", path.display()))?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
        .map_err(|e| format!("chmod {}: {e}", path.display()))?;
    Ok(listener)
}

struct SocketGuard {
    control: PathBuf,
    frames: PathBuf,
    pid: PathBuf,
}

impl Drop for SocketGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.control);
        let _ = fs::remove_file(&self.frames);
        let _ = fs::remove_file(&self.pid);
    }
}

fn start_screendump(
    qmp: Arc<Mutex<QmpState>>,
    hub: Arc<Mutex<Vec<SyncSender<Frame>>>>,
    frame_size: Arc<Mutex<Option<(u32, u32)>>>,
    stop: Arc<AtomicBool>,
    timing: Arc<Timing>,
) {
    std::thread::spawn(move || {
        let path = std::env::temp_dir().join(format!("macxvm-screen-{}.ppm", std::process::id()));
        let path_string = path.display().to_string();
        while !stop.load(Ordering::Relaxed) {
            if let Ok(Some(frame)) = qmp_screendump(&qmp, &path_string, &path) {
                publish(&hub, &frame_size, frame);
                timing.frame();
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
}

fn qmp_screendump(
    qmp: &Arc<Mutex<QmpState>>,
    path_string: &str,
    path: &std::path::Path,
) -> Result<Option<Frame>, String> {
    qmp_call(qmp, |client| client.screendump(path_string))?;
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    parse_ppm(&bytes)
}

fn parse_ppm(bytes: &[u8]) -> Result<Option<Frame>, String> {
    let mut fields = Vec::new();
    let mut index = 0;
    while fields.len() < 4 {
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index < bytes.len() && bytes[index] == b'#' {
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            continue;
        }
        let start = index;
        while index < bytes.len() && !bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if start == index {
            return Ok(None);
        }
        fields.push(&bytes[start..index]);
    }
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    if fields.len() < 4 || fields[0] != b"P6" {
        return Ok(None);
    }
    let width: u32 = std::str::from_utf8(fields[1])
        .map_err(|e| e.to_string())?
        .parse()
        .map_err(|e: std::num::ParseIntError| e.to_string())?;
    let height: u32 = std::str::from_utf8(fields[2])
        .map_err(|e| e.to_string())?
        .parse()
        .map_err(|e: std::num::ParseIntError| e.to_string())?;
    let needed = width as usize * height as usize * 3;
    if bytes.len().saturating_sub(index) < needed {
        return Ok(None);
    }
    let rgb = &bytes[index..index + needed];
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    for pixel in rgb.chunks_exact(3) {
        rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
    }
    Frame::new(width, height, rgba)
        .map(Some)
        .map_err(|e| e.to_string())
}

fn start_vnc(
    path: PathBuf,
    hub: Arc<Mutex<Vec<SyncSender<Frame>>>>,
    frame_size: Arc<Mutex<Option<(u32, u32)>>>,
    stop: Arc<AtomicBool>,
    timing: Arc<Timing>,
) {
    std::thread::spawn(move || {
        let mut missing = 0;
        while !stop.load(Ordering::Relaxed) {
            let mut client = match VncClient::connect_unix(&path) {
                Ok(client) => {
                    missing = 0;
                    client
                }
                Err(error) => {
                    if path.exists() {
                        missing = 0;
                    } else {
                        missing += 1;
                    }
                    if missing >= 5 {
                        eprintln!("macxvm-daemon: VNC socket is gone: {error}");
                        stop.store(true, Ordering::Relaxed);
                        break;
                    }
                    eprintln!("macxvm-daemon: VNC reconnect: {error}");
                    std::thread::sleep(Duration::from_secs(1));
                    continue;
                }
            };
            loop {
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                if let Err(error) = client.read_update() {
                    eprintln!("macxvm-daemon: VNC read, reconnecting: {error}");
                    break;
                }
                let framebuffer = client.framebuffer();
                let size = framebuffer.size();
                let Ok(frame) = Frame::new(size.width, size.height, framebuffer.rgba().to_vec())
                else {
                    stop.store(true, Ordering::Relaxed);
                    return;
                };
                publish(&hub, &frame_size, frame);
                timing.frame();
                if let Err(error) = client.request_update(true) {
                    eprintln!("macxvm-daemon: VNC request, reconnecting: {error}");
                    break;
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
}

fn scale_pointer(value: i64, extent: u32) -> i64 {
    if extent <= 1 {
        return 0;
    }
    let max = i64::from(extent - 1);
    (value.clamp(0, max) * 0x7fff / max).clamp(0, 0x7fff)
}

fn absolute_events(events: Vec<Value>, frame: Option<(u32, u32)>) -> Vec<Value> {
    let mut out = Vec::with_capacity(events.len());
    for event in events {
        if event.get("type").and_then(Value::as_str) != Some("move") {
            out.push(event);
            continue;
        }
        let Some((width, height)) = frame else {
            continue;
        };
        let Some(x) = event
            .get("data")
            .and_then(|data| data.get("x"))
            .and_then(Value::as_i64)
        else {
            continue;
        };
        let Some(y) = event
            .get("data")
            .and_then(|data| data.get("y"))
            .and_then(Value::as_i64)
        else {
            continue;
        };
        out.extend(macxvm_qmp::input::pointer_abs((
            scale_pointer(x, width),
            scale_pointer(y, height),
        )));
    }
    out
}

fn publish(
    hub: &Arc<Mutex<Vec<SyncSender<Frame>>>>,
    frame_size: &Arc<Mutex<Option<(u32, u32)>>>,
    frame: Frame,
) {
    *frame_size.lock().unwrap() = Some((frame.width, frame.height));
    let mut clients = hub.lock().unwrap();
    clients.retain(|tx| match tx.try_send(frame.clone()) {
        Ok(()) => true,
        Err(TrySendError::Full(_)) => true,
        Err(TrySendError::Disconnected(_)) => false,
    });
}

fn start_frames(listener: UnixListener, hub: Arc<Mutex<Vec<SyncSender<Frame>>>>) {
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let (tx, rx) = sync_channel::<Frame>(1);
            hub.lock().unwrap().push(tx);
            std::thread::spawn(move || {
                let mut stream = stream;
                while let Ok(frame) = rx.recv() {
                    if write_frame(&mut stream, &frame).is_err() {
                        break;
                    }
                }
            });
        }
    });
}

struct QmpState {
    client: QmpClient<std::os::unix::net::UnixStream>,
    path: PathBuf,
}

fn qmp_call<T>(
    qmp: &Arc<Mutex<QmpState>>,
    mut call: impl FnMut(
        &mut QmpClient<std::os::unix::net::UnixStream>,
    ) -> Result<T, macxvm_qmp::QmpError>,
) -> Result<T, String> {
    let mut state = qmp.lock().unwrap();
    match call(&mut state.client) {
        Ok(value) => Ok(value),
        Err(_) => {
            let mut client = macxvm_qmp::connect_unix(&state.path).map_err(|e| e.to_string())?;
            client.handshake().map_err(|e| e.to_string())?;
            let result = call(&mut client).map_err(|e| e.to_string());
            state.client = client;
            result
        }
    }
}

fn start_control(
    listener: UnixListener,
    qmp: Arc<Mutex<QmpState>>,
    ssh: SshTarget,
    stop: Arc<AtomicBool>,
    timing: Arc<Timing>,
    frame_size: Arc<Mutex<Option<(u32, u32)>>>,
) {
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let Ok(stream) = stream else { continue };
            let qmp = qmp.clone();
            let ssh = ssh.clone();
            let stop = stop.clone();
            let timing = timing.clone();
            let frame_size = frame_size.clone();
            std::thread::spawn(move || {
                let _ = handle_control(stream, qmp, ssh, stop, timing, frame_size);
            });
        }
    });
}

fn handle_control(
    stream: UnixStream,
    qmp: Arc<Mutex<QmpState>>,
    ssh: SshTarget,
    stop: Arc<AtomicBool>,
    timing: Arc<Timing>,
    frame_size: Arc<Mutex<Option<(u32, u32)>>>,
) -> Result<(), String> {
    let mut writer = stream.try_clone().map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream);
    loop {
        let request: Request = match read_json(&mut reader) {
            Ok(request) => request,
            Err(_) => return Ok(()),
        };
        let response = dispatch(&request, &qmp, &ssh, &stop, &timing, &frame_size);
        write_json(&mut writer, &response).map_err(|e| e.to_string())?;
        if request.cmd == command::SHUTDOWN {
            return Ok(());
        }
    }
}

fn dispatch(
    request: &Request,
    qmp: &Arc<Mutex<QmpState>>,
    ssh: &SshTarget,
    stop: &Arc<AtomicBool>,
    timing: &Arc<Timing>,
    frame_size: &Arc<Mutex<Option<(u32, u32)>>>,
) -> Response {
    let result: Result<Value, String> = match request.cmd.as_str() {
        command::PING => Ok(json!("pong")),
        command::STATUS => qmp_call(qmp, |client| client.status()),
        command::PAUSE => qmp_call(qmp, |client| client.pause()),
        command::RESUME => qmp_call(qmp, |client| client.resume()),
        command::POWERDOWN => qmp_call(qmp, |client| client.powerdown()),
        command::QUIT => qmp_call(qmp, |client| client.quit()),
        command::INPUT => (|| {
            let events: Vec<Value> =
                serde_json::from_value(request.args.get(arg::EVENTS).cloned().unwrap_or(json!([])))
                    .map_err(|e| e.to_string())?;
            let frame = *frame_size.lock().unwrap();
            let events = absolute_events(events, frame);
            qmp_call(qmp, |client| client.input(events.clone())).inspect(|_| timing.mark_input())
        })(),
        command::WINDOWS => macxvm_guest::apps::list_windows(ssh)
            .and_then(|windows| {
                serde_json::to_value(windows)
                    .map_err(|e| macxvm_guest::GuestError::Apps(e.to_string()))
            })
            .map_err(|e| e.to_string()),
        command::APPS => macxvm_guest::apps::list(ssh)
            .and_then(|apps| {
                serde_json::to_value(apps)
                    .map_err(|e| macxvm_guest::GuestError::Apps(e.to_string()))
            })
            .map_err(|e| e.to_string()),
        command::CLIPBOARD_GET => macxvm_guest::clipboard::get(ssh)
            .map(Value::String)
            .map_err(|e| e.to_string()),
        command::CLIPBOARD_SET => {
            let text = request
                .args
                .get(arg::TEXT)
                .and_then(Value::as_str)
                .unwrap_or_default();
            macxvm_guest::clipboard::set(ssh, text)
                .map(|_| json!("ok"))
                .map_err(|e| e.to_string())
        }
        command::LAUNCH => {
            let bundle = request
                .args
                .get(arg::BUNDLE_ID)
                .and_then(Value::as_str)
                .unwrap_or_default();
            macxvm_guest::apps::launch(ssh, bundle)
                .map(|_| json!("ok"))
                .map_err(|e| e.to_string())
        }
        command::INSTALLER => macxvm_guest::apps::installer_running(ssh)
            .map(Value::Bool)
            .map_err(|e| e.to_string()),
        command::AUDIO => macxvm_guest::audio::status(ssh)
            .and_then(|devices| {
                serde_json::to_value(devices)
                    .map_err(|e| macxvm_guest::GuestError::Apps(e.to_string()))
            })
            .map_err(|e| e.to_string()),
        command::LATENCY => Ok(timing.last().map_or(Value::Null, |us| json!(us))),
        command::SHUTDOWN => {
            stop.store(true, Ordering::Relaxed);
            Ok(json!("bye"))
        }
        other => Err(format!("unknown command {other}")),
    };
    match result {
        Ok(data) => Response {
            id: request.id,
            ok: true,
            data,
            error: String::new(),
        },
        Err(error) => Response {
            id: request.id,
            ok: false,
            data: Value::Null,
            error,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timing_measures_input_to_the_next_frame() {
        let timing = Timing::default();
        assert!(timing.last().is_none());
        timing.mark_input();
        std::thread::sleep(Duration::from_millis(1));
        timing.frame();
        assert!(timing.last().unwrap() >= 1000);
        let after = timing.last();
        timing.frame();
        assert_eq!(
            timing.last(),
            after,
            "a frame without input keeps the last sample"
        );
    }

    #[test]
    fn private_sockets_are_owner_only() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("control.sock");
        let _listener = bind_private(&path).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[test]
    fn pointer_moves_become_absolute_axis_events() {
        let events = absolute_events(
            vec![json!({"type": "move", "data": { "x": 1919, "y": 1079 }})],
            Some((1920, 1080)),
        );
        assert_eq!(
            events,
            vec![
                json!({"type": "abs", "data": { "axis": "x", "value": 0x7fff }}),
                json!({"type": "abs", "data": { "axis": "y", "value": 0x7fff }}),
            ]
        );
        let origin = absolute_events(
            vec![json!({"type": "move", "data": { "x": 0, "y": 0 }})],
            Some((1920, 1080)),
        );
        assert_eq!(origin[0]["data"]["value"], 0);
        assert_eq!(origin[1]["data"]["value"], 0);
    }

    #[test]
    fn pointer_moves_wait_for_a_frame_and_other_events_pass() {
        let key = json!({"type": "key", "data": { "down": true }});
        assert_eq!(absolute_events(vec![key.clone()], None), vec![key]);
        assert!(absolute_events(
            vec![json!({"type": "move", "data": { "x": 5, "y": 5 }})],
            None
        )
        .is_empty());
    }

    #[test]
    fn a_missing_qmp_socket_cleans_up_the_daemon_files() {
        let dir = tempfile::tempdir().unwrap();
        let config = BrokerConfig {
            vm: "mac".into(),
            control_socket: dir.path().join("control.sock"),
            frames_socket: dir.path().join("frames.sock"),
            pidfile: dir.path().join("daemon.pid"),
            qmp_socket: dir.path().join("missing-qmp.sock"),
            vnc_socket: dir.path().join("missing-vnc.sock"),
            ssh: SshTarget {
                host: "127.0.0.1".into(),
                port: 22,
                user: "macxvm".into(),
                key: dir.path().join("missing-key"),
            },
        };
        assert!(run(config).is_err());
        assert!(!dir.path().join("control.sock").exists());
        assert!(!dir.path().join("frames.sock").exists());
        assert!(!dir.path().join("daemon.pid").exists());
    }

    #[test]
    fn the_broker_serves_control_and_frames_then_shuts_down() {
        use crate::protocol::{ControlClient, FrameClient};
        use serde_json::json;
        use std::io::{BufRead, BufReader, Write};
        use std::os::unix::net::UnixListener;

        let dir = tempfile::tempdir().unwrap();
        let qmp_path = dir.path().join("qmp.sock");
        let vnc_path = dir.path().join("vnc.sock");
        let qmp_listener = UnixListener::bind(&qmp_path).unwrap();
        let _qmp_thread = std::thread::spawn(move || {
            let (stream, _) = qmp_listener.accept().unwrap();
            let mut writer = stream.try_clone().unwrap();
            let mut reader = BufReader::new(stream);
            writer.write_all(b"{\"QMP\":{}}\n").unwrap();
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                let value: serde_json::Value = serde_json::from_str(&line).unwrap();
                let id = value.get("id").cloned().unwrap_or(json!(0));
                let returned =
                    if value.get("execute").and_then(|v| v.as_str()) == Some("query-status") {
                        json!({ "running": true })
                    } else {
                        json!({})
                    };
                let response = json!({ "return": returned, "id": id });
                writer
                    .write_all(format!("{response}\n").as_bytes())
                    .unwrap();
            }
        });
        let vnc_listener = UnixListener::bind(&vnc_path).unwrap();
        let _vnc_thread = std::thread::spawn(move || {
            let (mut stream, _) = vnc_listener.accept().unwrap();
            let mut init = Vec::new();
            init.extend_from_slice(b"RFB 003.008\n");
            init.push(1);
            init.push(1);
            init.extend_from_slice(&0u32.to_be_bytes());
            init.extend_from_slice(&2u16.to_be_bytes());
            init.extend_from_slice(&2u16.to_be_bytes());
            let mut fmt = [0u8; 16];
            fmt[0] = 32;
            fmt[1] = 24;
            fmt[3] = 1;
            init.extend_from_slice(&fmt);
            init.extend_from_slice(&0u32.to_be_bytes());
            let mut update = Vec::new();
            update.push(0);
            update.push(0);
            update.extend_from_slice(&1u16.to_be_bytes());
            update.extend_from_slice(&0u16.to_be_bytes());
            update.extend_from_slice(&0u16.to_be_bytes());
            update.extend_from_slice(&2u16.to_be_bytes());
            update.extend_from_slice(&2u16.to_be_bytes());
            update.extend_from_slice(&0i32.to_be_bytes());
            update.extend_from_slice(&[0u8; 16]);
            stream.write_all(&init).unwrap();
            for _ in 0..40 {
                if stream.write_all(&update).is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
        });

        let config = BrokerConfig {
            vm: "mac".into(),
            control_socket: dir.path().join("control.sock"),
            frames_socket: dir.path().join("frames.sock"),
            pidfile: dir.path().join("daemon.pid"),
            qmp_socket: qmp_path,
            vnc_socket: vnc_path,
            ssh: SshTarget {
                host: "127.0.0.1".into(),
                port: 22,
                user: "macxvm".into(),
                key: dir.path().join("missing-key"),
            },
        };
        let broker = std::thread::spawn(move || run(config));
        let control_path = dir.path().join("control.sock");
        let mut client = None;
        for _ in 0..50 {
            if let Ok(mut candidate) = ControlClient::connect(&control_path) {
                if candidate.ping().is_ok() {
                    client = Some(candidate);
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let mut client = client.expect("control socket");
        let status = client.status().unwrap();
        assert_eq!(status["running"], true);

        let frame_path = dir.path().join("frames.sock");
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            if let Ok(mut frames) = FrameClient::connect(&frame_path) {
                let _ = tx.send(frames.read_frame().map(|f| (f.width, f.height)));
            }
        });
        let frame = rx
            .recv_timeout(Duration::from_secs(3))
            .expect("a frame")
            .unwrap();
        assert_eq!(frame, (2, 2));

        client.shutdown().unwrap();
        let _ = broker.join();
    }

    #[test]
    fn publishing_drops_a_dead_subscriber() {
        let hub = Arc::new(Mutex::new(Vec::new()));
        let (tx, rx) = sync_channel(1);
        hub.lock().unwrap().push(tx);
        drop(rx);
        let frame = Frame::new(1, 1, vec![0u8; 4]).unwrap();
        publish(&hub, &Arc::new(Mutex::new(None)), frame);
        assert!(hub.lock().unwrap().is_empty());
    }
}
