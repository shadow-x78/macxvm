// MacXVM - redacted diagnostics archive (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use macxvm_backend::manifest::sha256_hex;
use macxvm_backend::{Backend, Paths, ReimsCtl, VmPaths};
use macxvm_daemon::protocol::ControlClient;
use macxvm_guest::ssh::SshTarget;

const SECRET_MARKERS: &[&str] = &[
    "serial",
    "osk",
    "password",
    "token",
    "authorization",
    "ssh-ed25519",
    "ssh-rsa",
    "private key",
    "secret",
];

pub fn redact(input: &str) -> String {
    input
        .lines()
        .map(|line| {
            let lower = line.to_ascii_lowercase();
            if lower.contains("ssh-ed25519")
                || lower.contains("ssh-rsa")
                || lower.contains("private key")
                || lower.contains("authorization")
            {
                return "[redacted]".to_string();
            }
            if SECRET_MARKERS.iter().any(|marker| lower.contains(marker)) {
                let key = line.split([':', '=']).next().unwrap_or("redacted").trim();
                format!("{key}: [redacted]")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn run(
    name: &str,
    ssh_user: &str,
    key: Option<PathBuf>,
    output: Option<PathBuf>,
    json: bool,
) -> Result<bool> {
    let paths = Paths::discover()?;
    let stamp = macxvm_backend::unix_now();
    let dir = output.unwrap_or_else(|| paths.diagnostics_dir().join(format!("{name}-{stamp}")));
    fs::create_dir_all(&dir)?;

    let checks = crate::doctor::collect(Some(&paths), None);
    write_json(&dir.join("host.json"), &checks)?;
    write_text(
        &dir.join("host.txt"),
        &format!(
            "kernel: {}\nmax_map_count: {}\nsummary: {} pass, {} warn, {} fail\n",
            command("uname", &["-r"]),
            fs::read_to_string("/proc/sys/vm/max_map_count")
                .unwrap_or_default()
                .trim(),
            checks.summary.pass,
            checks.summary.warn,
            checks.summary.fail
        ),
    )?;

    if let Ok(backend) = Backend::current(&paths) {
        match backend.manifest() {
            Ok(manifest) => {
                write_json(&dir.join("backend.json"), &manifest)?;
                write_text(
                    &dir.join("backend.txt"),
                    &format!(
                        "root: {}\nrevision: {}\n",
                        backend.root.display(),
                        manifest.revision
                    ),
                )?;
            }
            Err(error) => write_text(
                &dir.join("backend.txt"),
                &format!("root: {}\nmanifest: {error}\n", backend.root.display()),
            )?,
        }
    } else {
        write_text(&dir.join("backend.txt"), "no current backend\n")?;
    }

    let ctl = ReimsCtl::discover(&paths).ok();
    if let Some(ctl) = &ctl {
        write_text(
            &dir.join("reims-ctl.txt"),
            &redact(&format!(
                "$ reims-ctl doctor\n{}\n$ reims-ctl gpus\n{}\n$ reims-ctl list\n{}\n",
                ctl.doctor().unwrap_or_else(|e| e.to_string()),
                ctl.gpus().unwrap_or_else(|e| e.to_string()),
                ctl.list().unwrap_or_else(|e| e.to_string())
            )),
        )?;
    }

    let gpu = format!(
        "$ vulkaninfo --summary\n{}\n$ nvidia-smi\n{}\n",
        command("vulkaninfo", &["--summary"]),
        command(
            "nvidia-smi",
            &["--query-gpu=name,driver_version", "--format=csv,noheader"]
        )
    );
    write_text(&dir.join("gpu.txt"), &redact(&gpu))?;

    let vm = VmPaths::discover(name).ok();
    if let Some(vm) = &vm {
        let detail = format!(
            "dir: {}\nqmp: {}\nvnc: {}\ndaemon-control: {}\ndaemon-frames: {}\npid: {:?}\nrunning: {}\nssh-port: {:?}\n",
            vm.dir.display(),
            vm.qmp_socket.display(),
            vm.vnc_socket.display(),
            vm.daemon_control.display(),
            vm.daemon_frames.display(),
            vm.pid(),
            vm.is_running(),
            vm.ssh_port()
        );
        write_text(&dir.join("vm.txt"), &redact(&detail))?;
        if let Ok(log) = fs::read_to_string(&vm.qemu_log) {
            let lines: Vec<&str> = log.lines().collect();
            let tail = lines
                .iter()
                .skip(lines.len().saturating_sub(500))
                .copied()
                .collect::<Vec<_>>()
                .join("\n");
            write_text(&dir.join("qemu.log"), &redact(&tail))?;
        }
        let daemon = match ControlClient::connect(&vm.daemon_control) {
            Ok(mut client) => match client.status() {
                Ok(status) => format!("running\n{status}\n"),
                Err(error) => format!("error: {error}\n"),
            },
            Err(_) => "not running\n".into(),
        };
        write_text(&dir.join("daemon.txt"), &redact(&daemon))?;

        let paths = Paths::discover()?;
        let key = key.unwrap_or_else(|| paths.ssh_key());
        if let Some(port) = vm.ssh_port() {
            let target = SshTarget::loopback(port, ssh_user, key);
            let windows = match macxvm_guest::apps::list_windows(&target) {
                Ok(windows) => serde_json::to_string_pretty(&windows)?,
                Err(error) => format!("window list error: {error}"),
            };
            write_text(&dir.join("windows.json"), &redact(&windows))?;
        }
    } else {
        write_text(&dir.join("vm.txt"), "VM is not in the reims-ctl registry\n")?;
    }

    let manifest = file_manifest(&dir)?;
    write_json(&dir.join("manifest.json"), &manifest)?;
    let archive = dir.with_extension("tar.gz");
    let status = Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(&dir)
        .arg(".")
        .status();
    let archive = match status {
        Ok(status) if status.success() => Some(archive),
        _ => None,
    };
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "dir": dir,
                "archive": archive,
                "files": manifest,
            }))?
        );
    } else {
        println!("diagnostics: {}", dir.display());
        if let Some(archive) = &archive {
            println!("archive: {}", archive.display());
        }
    }
    Ok(true)
}

fn file_manifest(dir: &Path) -> Result<Vec<serde_json::Value>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let bytes = fs::read(entry.path())?;
        files.push(serde_json::json!({
            "name": entry.file_name().to_string_lossy(),
            "bytes": bytes.len(),
            "sha256": sha256_hex(&bytes),
        }));
    }
    files.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    Ok(files)
}

fn write_text(path: &Path, text: &str) -> Result<()> {
    fs::write(path, redact(text)).with_context(|| format!("write {}", path.display()))
}

fn write_json(path: &Path, value: &impl serde::Serialize) -> Result<()> {
    fs::write(path, serde_json::to_vec_pretty(value)?)
        .with_context(|| format!("write {}", path.display()))
}

fn command(program: &str, args: &[&str]) -> String {
    match Command::new(program).args(args).output() {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            format!(
                "{}{}",
                stdout.trim(),
                if stderr.trim().is_empty() {
                    String::new()
                } else {
                    format!("\n{}", stderr.trim())
                }
            )
        }
        Err(error) => format!("{program}: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_are_redacted() {
        let text = "serial: C02XYZ\nname: mac\npassword=secret\ntoken: abc\n";
        let redacted = redact(text);
        assert!(redacted.contains("serial: [redacted]"));
        assert!(redacted.contains("password: [redacted]"));
        assert!(redacted.contains("token: [redacted]"));
        assert!(redacted.contains("name: mac"));
    }

    #[test]
    fn ssh_keys_are_redacted() {
        let redacted = redact("ssh-ed25519 AAAAC3Nza user@host\n");
        assert_eq!(redacted, "[redacted]");
    }

    #[test]
    fn ordinary_lines_survive() {
        assert_eq!(redact("kernel: 7.3.8\n"), "kernel: 7.3.8");
    }
}
