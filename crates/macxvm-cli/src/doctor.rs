// MacXVM - host readiness checks (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::fs;
use std::process::Command;

use anyhow::Result;
use macxvm_backend::ops::{first_line, parse_vulkan_api};
use macxvm_backend::{unix_now, Backend, Paths, ReimsCtl};
use serde::{Deserialize, Serialize};

pub const MIN_KERNEL: (u64, u64) = (7, 2);
pub const MIN_VULKAN: (u32, u32) = (1, 3);
pub const MIN_MAP_COUNT: u64 = 1_048_576;
pub const MIN_FREE_KIB: u64 = 40 * 1024 * 1024;
pub const WARN_FREE_KIB: u64 = 10 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Check {
    pub id: String,
    pub title: String,
    pub status: Status,
    pub required: bool,
    pub evidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub schema: String,
    pub generated_at: u64,
    pub checks: Vec<Check>,
    pub summary: Summary,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Summary {
    pub pass: usize,
    pub warn: usize,
    pub fail: usize,
    pub required_fail: usize,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.summary.required_fail == 0
    }
}

pub fn run(json: bool, backend_override: Option<&std::path::Path>) -> Result<bool> {
    let paths = Paths::discover().ok();
    let report = collect(paths.as_ref(), backend_override);
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        print_report(&report);
    }
    Ok(report.ok())
}

pub fn collect(paths: Option<&Paths>, backend_override: Option<&std::path::Path>) -> Report {
    let checks = vec![
        kernel(),
        device("kvm", "KVM device", "/dev/kvm"),
        device("udmabuf", "udmabuf device", "/dev/udmabuf"),
        map_count(),
        vulkan(),
        nvidia(),
        kvm_group(),
        session(),
        disk(),
        reims(paths),
        backend(paths, backend_override),
        backend_deps(paths),
    ];

    let mut summary = Summary::default();
    for check in &checks {
        match check.status {
            Status::Pass => summary.pass += 1,
            Status::Warn => summary.warn += 1,
            Status::Fail => {
                summary.fail += 1;
                if check.required {
                    summary.required_fail += 1;
                }
            }
        }
    }
    Report {
        schema: "macxvm-doctor-v1".into(),
        generated_at: unix_now(),
        checks,
        summary,
    }
}

fn check(
    id: &str,
    title: &str,
    status: Status,
    required: bool,
    evidence: impl Into<String>,
) -> Check {
    Check {
        id: id.into(),
        title: title.into(),
        status,
        required,
        evidence: evidence.into(),
    }
}

fn kernel() -> Check {
    match command("uname", &["-r"]) {
        Some(out) if out.ok => {
            let release = out.stdout.trim().to_string();
            match parse_kernel(&release) {
                Some(version) if version >= MIN_KERNEL => check(
                    "kernel",
                    "Linux kernel",
                    Status::Pass,
                    true,
                    format!("{release} (>= {}.{})", MIN_KERNEL.0, MIN_KERNEL.1),
                ),
                Some((major, minor)) => check(
                    "kernel",
                    "Linux kernel",
                    Status::Fail,
                    true,
                    format!(
                        "{release}: {major}.{minor} is older than {}.{}; upgrade the kernel",
                        MIN_KERNEL.0, MIN_KERNEL.1
                    ),
                ),
                None => check(
                    "kernel",
                    "Linux kernel",
                    Status::Fail,
                    true,
                    format!("cannot parse the release {release:?}"),
                ),
            }
        }
        Some(out) => check(
            "kernel",
            "Linux kernel",
            Status::Fail,
            true,
            format!("uname failed: {}", first_line(&out.stderr)),
        ),
        None => check(
            "kernel",
            "Linux kernel",
            Status::Fail,
            true,
            "uname is missing",
        ),
    }
}

fn device(id: &str, title: &str, path: &str) -> Check {
    match fs::OpenOptions::new().read(true).write(true).open(path) {
        Ok(_) => check(id, title, Status::Pass, true, path),
        Err(e) => check(id, title, Status::Fail, true, format!("{path}: {e}")),
    }
}

fn map_count() -> Check {
    let raw = match fs::read_to_string("/proc/sys/vm/max_map_count") {
        Ok(raw) => raw,
        Err(error) => {
            return check(
                "max_map_count",
                "vm.max_map_count",
                Status::Warn,
                false,
                format!("cannot read /proc/sys/vm/max_map_count: {error}"),
            )
        }
    };
    let value = match raw.trim().parse::<u64>() {
        Ok(value) => value,
        Err(error) => {
            return check(
                "max_map_count",
                "vm.max_map_count",
                Status::Warn,
                false,
                format!("cannot parse /proc/sys/vm/max_map_count: {error}"),
            )
        }
    };
    if value >= MIN_MAP_COUNT {
        check(
            "max_map_count",
            "vm.max_map_count",
            Status::Pass,
            false,
            format!("{value}"),
        )
    } else {
        check(
            "max_map_count",
            "vm.max_map_count",
            Status::Warn,
            false,
            format!(
                "{value}; set vm.max_map_count={MIN_MAP_COUNT} with sysctl -w, then persist it"
            ),
        )
    }
}

fn vulkan() -> Check {
    match command("vulkaninfo", &["--summary"]) {
        Some(out) if out.ok => {
            let api = parse_vulkan_api(&out.stdout).map(|(major, minor, _)| (major, minor));
            let names = device_names(&out.stdout);
            let nvidia = names
                .iter()
                .find(|name| name.to_ascii_lowercase().contains("nvidia"));
            match api {
                Some((major, minor)) if (major, minor) < MIN_VULKAN => check(
                    "vulkan",
                    "Vulkan 1.3 device",
                    Status::Fail,
                    true,
                    format!(
                        "Vulkan {major}.{minor}: the runtime needs {}.{}",
                        MIN_VULKAN.0, MIN_VULKAN.1
                    ),
                ),
                Some((major, minor)) => match nvidia {
                    Some(name) => check(
                        "vulkan",
                        "Vulkan 1.3 device",
                        Status::Pass,
                        true,
                        format!("Vulkan {major}.{minor}; {name}"),
                    ),
                    None => check(
                        "vulkan",
                        "Vulkan 1.3 device",
                        Status::Fail,
                        true,
                        format!(
                            "Vulkan {major}.{minor}, but no NVIDIA device ({})",
                            if names.is_empty() {
                                "vulkaninfo listed none".to_string()
                            } else {
                                names.join(", ")
                            }
                        ),
                    ),
                },
                None => check(
                    "vulkan",
                    "Vulkan 1.3 device",
                    Status::Fail,
                    true,
                    "vulkaninfo printed no apiVersion",
                ),
            }
        }
        Some(out) => check(
            "vulkan",
            "Vulkan 1.3 device",
            Status::Fail,
            true,
            first_line(&out.stderr),
        ),
        None => check(
            "vulkan",
            "Vulkan 1.3 device",
            Status::Fail,
            true,
            "vulkaninfo is missing (install vulkan-tools)",
        ),
    }
}

fn nvidia() -> Check {
    match command(
        "nvidia-smi",
        &["--query-gpu=name,driver_version", "--format=csv,noheader"],
    ) {
        Some(out) if out.ok && !out.stdout.trim().is_empty() => check(
            "nvidia",
            "NVIDIA driver",
            Status::Pass,
            true,
            out.stdout.trim().replace('\n', "; "),
        ),
        Some(out) => check(
            "nvidia",
            "NVIDIA driver",
            Status::Fail,
            true,
            first_line(if out.stderr.trim().is_empty() {
                &out.stdout
            } else {
                &out.stderr
            })
            .to_string(),
        ),
        None => check(
            "nvidia",
            "NVIDIA driver",
            Status::Fail,
            true,
            "nvidia-smi is missing",
        ),
    }
}

fn kvm_group() -> Check {
    let groups = command("id", &["-nG"]).map(|o| o.stdout);
    let in_group = groups
        .as_deref()
        .map(|g| g.split_whitespace().any(|name| name == "kvm"))
        .unwrap_or(false);
    if in_group {
        check(
            "kvm_group",
            "kvm group",
            Status::Pass,
            false,
            "current user is in kvm",
        )
    } else {
        check(
            "kvm_group",
            "kvm group",
            Status::Warn,
            false,
            "current user is not in kvm; sudo usermod -aG kvm $USER (log in again)",
        )
    }
}

pub fn desktop_session() -> Option<&'static str> {
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        Some("wayland")
    } else if std::env::var_os("DISPLAY").is_some() {
        Some("x11")
    } else {
        None
    }
}

fn session() -> Check {
    match desktop_session() {
        Some(kind) => check("session", "desktop session", Status::Pass, true, kind),
        None => check(
            "session",
            "desktop session",
            Status::Fail,
            true,
            "no Wayland or X11 session; run the manager from the desktop, not a bare TTY",
        ),
    }
}

fn disk() -> Check {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    match command("df", &["-Pk", &home]) {
        Some(out) if out.ok => match parse_df_available(&out.stdout) {
            Some(kib) => {
                let gib = kib / 1024 / 1024;
                if kib >= MIN_FREE_KIB {
                    check(
                        "disk",
                        "free disk",
                        Status::Pass,
                        true,
                        format!("{gib} GiB free under {home}"),
                    )
                } else if kib >= WARN_FREE_KIB {
                    check(
                        "disk",
                        "free disk",
                        Status::Warn,
                        true,
                        format!("{gib} GiB free; the backend build and installer need space"),
                    )
                } else {
                    check(
                        "disk",
                        "free disk",
                        Status::Fail,
                        true,
                        format!("{gib} GiB free under {home}"),
                    )
                }
            }
            None => check("disk", "free disk", Status::Fail, true, "cannot parse df"),
        },
        Some(out) => check(
            "disk",
            "free disk",
            Status::Fail,
            true,
            first_line(&out.stderr),
        ),
        None => check("disk", "free disk", Status::Fail, true, "df is missing"),
    }
}

fn reims(paths: Option<&Paths>) -> Check {
    let found = paths
        .and_then(|p| ReimsCtl::discover(p).ok())
        .or_else(ReimsCtl::in_path);
    match found {
        Some(ctl) => check(
            "reims_ctl",
            "reims-ctl",
            Status::Pass,
            false,
            ctl.path().display().to_string(),
        ),
        None => check(
            "reims_ctl",
            "reims-ctl",
            Status::Warn,
            false,
            "not installed; `macxvm backend build` builds the pinned one",
        ),
    }
}

fn backend(paths: Option<&Paths>, override_path: Option<&std::path::Path>) -> Check {
    if let Some(path) = override_path {
        return match Backend::at(path.to_path_buf()).manifest() {
            Ok(manifest) => check(
                "backend",
                "backend",
                Status::Pass,
                false,
                format!("{} ({})", path.display(), manifest.revision),
            ),
            Err(e) => check(
                "backend",
                "backend",
                Status::Warn,
                false,
                format!("{}: {e}", path.display()),
            ),
        };
    }
    let Some(paths) = paths else {
        return check("backend", "backend", Status::Warn, false, "HOME is not set");
    };
    match Backend::current(paths) {
        Ok(backend) => match backend.manifest() {
            Ok(manifest) => check(
                "backend",
                "backend",
                Status::Pass,
                false,
                format!("{} ({})", backend.root.display(), manifest.revision),
            ),
            Err(e) => check(
                "backend",
                "backend",
                Status::Warn,
                false,
                format!("{}: {e}", backend.root.display()),
            ),
        },
        Err(_) => check(
            "backend",
            "backend",
            Status::Warn,
            false,
            "no current backend; `macxvm backend build`",
        ),
    }
}

fn backend_deps(paths: Option<&Paths>) -> Check {
    if paths.is_some_and(|paths| Backend::current(paths).is_ok()) {
        return check(
            "backend_deps",
            "backend build dependencies",
            Status::Pass,
            false,
            "backend is built; headers are only needed for rebuilds",
        );
    }
    let libs = [
        "glib-2.0",
        "pixman-1",
        "slirp",
        "gnutls",
        "libusb-1.0",
        "gtk+-3.0",
    ];
    let programs = ["meson", "ninja", "cmake", "rustup"];
    let mut missing = Vec::new();
    for lib in libs {
        if command("pkg-config", &["--modversion", lib]).is_none_or(|out| !out.ok) {
            missing.push(lib.to_string());
        }
    }
    for program in programs {
        if find_in_path(program).is_none() {
            missing.push(program.to_string());
        }
    }
    if missing.is_empty() {
        check(
            "backend_deps",
            "backend build dependencies",
            Status::Pass,
            false,
            format!("{}; {}", libs.join(", "), programs.join(", ")),
        )
    } else {
        check(
            "backend_deps",
            "backend build dependencies",
            Status::Warn,
            false,
            format!("missing: {}", missing.join(", ")),
        )
    }
}

fn find_in_path(program: &str) -> Option<std::path::PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(program);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[derive(Debug)]
struct CmdOut {
    ok: bool,
    stdout: String,
    stderr: String,
}

fn command(program: &str, args: &[&str]) -> Option<CmdOut> {
    Command::new(program)
        .args(args)
        .output()
        .ok()
        .map(|out| CmdOut {
            ok: out.status.success(),
            stdout: String::from_utf8_lossy(&out.stdout).to_string(),
            stderr: String::from_utf8_lossy(&out.stderr).to_string(),
        })
}

fn parse_kernel(release: &str) -> Option<(u64, u64)> {
    let mut parts = release
        .split(|c: char| !c.is_ascii_digit())
        .filter(|part| !part.is_empty());
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

fn device_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in text.lines() {
        if let Some(index) = line.find("deviceName") {
            let rest = line[index + "deviceName".len()..].trim();
            let rest = rest.trim_start_matches('=').trim();
            if !rest.is_empty() && !names.iter().any(|name: &String| name == rest) {
                names.push(rest.to_string());
            }
        }
    }
    names
}

fn parse_df_available(text: &str) -> Option<u64> {
    let line = text.lines().rev().find(|line| !line.trim().is_empty())?;
    let fields: Vec<&str> = line.split_whitespace().collect();
    fields.get(3)?.parse().ok()
}

fn print_report(report: &Report) {
    println!("MacXVM host check");
    for check in &report.checks {
        let mark = match check.status {
            Status::Pass => "ok",
            Status::Warn => "warn",
            Status::Fail => "fail",
        };
        println!("  [{mark:>4}] {:<14} {}", check.id, check.evidence);
    }
    println!(
        "{} passed, {} warnings, {} failed",
        report.summary.pass, report.summary.warn, report.summary.fail
    );
    if !report.ok() {
        println!("fix the required failures before `macxvm setup`");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_versions_parse() {
        assert_eq!(parse_kernel("7.3.8-300.fc45.x86_64"), Some((7, 3)));
        assert_eq!(parse_kernel("7.2"), Some((7, 2)));
        assert_eq!(parse_kernel("6.14.0-generic"), Some((6, 14)));
        assert_eq!(parse_kernel("nope"), None);
    }

    #[test]
    fn vulkan_versions_parse_from_summary() {
        let text = "Vulkan Instance Version: 1.4.318\n\napiVersion = 1.3.280 (1.3.280)\n";
        assert_eq!(
            parse_vulkan_api(text).map(|(major, minor, _)| (major, minor)),
            Some((1, 3))
        );
        assert_eq!(parse_vulkan_api("nothing"), None);
    }

    #[test]
    fn df_available_is_the_fourth_field_of_the_last_line() {
        let text = "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/nvme0n1p2 100000000 40000000 60000000 40% /\n";
        assert_eq!(parse_df_available(text), Some(60_000_000));
    }

    #[test]
    fn a_report_with_a_required_failure_is_not_ok() {
        let mut report = Report {
            schema: "x".into(),
            generated_at: 0,
            checks: vec![check("k", "k", Status::Fail, true, "x")],
            summary: Summary::default(),
        };
        report.summary.required_fail = 1;
        assert!(!report.ok());
    }
}
