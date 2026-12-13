// MacXVM - reims-ctl process wrapper (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::paths::Paths;
use crate::BackendError;

#[derive(Debug, Default, Clone)]
pub struct VmFlags {
    pub macos: Option<String>,
    pub cpus: Option<u32>,
    pub memory: Option<String>,
    pub disk_size: Option<String>,
    pub ssh_port: Option<u16>,
    pub gpu: Option<String>,
    pub displays: Option<u32>,
    pub resolution: Option<String>,
    pub audio: Option<String>,
    pub audio_backend: Option<String>,
    pub network: Option<String>,
    pub disk_controller: Option<String>,
    pub mac: Option<String>,
    pub borderless: Option<bool>,
    pub capture: Option<bool>,
    pub logs: Option<bool>,
    pub log_level: Option<String>,
    pub stop_timeout: Option<u64>,
    pub env: Vec<String>,
    pub extra_args: Option<String>,
}

impl VmFlags {
    pub fn args(&self) -> Vec<String> {
        fn push(args: &mut Vec<String>, flag: &str, value: impl ToString) {
            args.push(flag.to_string());
            args.push(value.to_string());
        }
        let mut args = Vec::new();
        if let Some(value) = &self.macos {
            push(&mut args, "--macos", value);
        }
        if let Some(value) = self.cpus {
            push(&mut args, "--cpus", value);
        }
        if let Some(value) = &self.memory {
            push(&mut args, "--memory", value);
        }
        if let Some(value) = &self.disk_size {
            push(&mut args, "--disk-size", value);
        }
        if let Some(value) = self.ssh_port {
            push(&mut args, "--ssh-port", value);
        }
        if let Some(value) = &self.gpu {
            push(&mut args, "--gpu", value);
        }
        if let Some(value) = self.displays {
            push(&mut args, "--displays", value);
        }
        if let Some(value) = &self.resolution {
            push(&mut args, "--resolution", value);
        }
        if let Some(value) = &self.audio {
            push(&mut args, "--audio", value);
        }
        if let Some(value) = &self.audio_backend {
            push(&mut args, "--audio-backend", value);
        }
        if let Some(value) = &self.network {
            push(&mut args, "--network", value);
        }
        if let Some(value) = &self.disk_controller {
            push(&mut args, "--disk-controller", value);
        }
        if let Some(value) = &self.mac {
            push(&mut args, "--mac", value);
        }
        if let Some(value) = self.borderless {
            push(&mut args, "--borderless", value);
        }
        if let Some(value) = self.capture {
            push(&mut args, "--capture", value);
        }
        if let Some(value) = self.logs {
            push(&mut args, "--logs", value);
        }
        if let Some(value) = &self.log_level {
            push(&mut args, "--log-level", value);
        }
        if let Some(value) = self.stop_timeout {
            push(&mut args, "--stop-timeout", value);
        }
        for value in &self.env {
            push(&mut args, "--env", value);
        }
        if let Some(value) = &self.extra_args {
            push(&mut args, "--extra-args", value);
        }
        args
    }
}

pub const WINDOW_ICON_PNG: &[u8] = include_bytes!("../../../data/macxvm.png");

#[derive(Debug, Clone)]
pub struct ReimsCtl {
    path: PathBuf,
    qemu: Option<PathBuf>,
}

impl ReimsCtl {
    pub fn at(path: PathBuf) -> Self {
        let qemu = path.parent().and_then(Path::parent).and_then(|root| {
            let branded = root.join("qemu/bin/MacXVM");
            let plain = root.join("qemu/bin/qemu-system-x86_64");
            if branded.is_file() {
                Some(branded)
            } else if plain.is_file() {
                Some(plain)
            } else {
                None
            }
        });
        Self { path, qemu }
    }

    pub fn in_backend(root: &Path) -> Option<Self> {
        let candidate = root.join("bin/reims-ctl");
        is_executable(&candidate).then(|| Self::at(candidate))
    }

    pub fn discover(paths: &Paths) -> Result<Self, BackendError> {
        let current = paths.backend_current().join("bin").join("reims-ctl");
        if is_executable(&current) {
            return Ok(Self::at(current));
        }
        Self::in_path().ok_or(BackendError::ReimsCtlMissing)
    }

    pub fn in_path() -> Option<Self> {
        std::env::split_paths(&std::env::var_os("PATH")?)
            .map(|dir| dir.join("reims-ctl"))
            .find(|candidate| is_executable(candidate))
            .map(Self::at)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn run(&self, args: &[&str]) -> Result<String, BackendError> {
        self.run_owned(
            &args
                .iter()
                .map(|arg| (*arg).to_string())
                .collect::<Vec<_>>(),
        )
    }

    fn window_icon(&self) -> Option<PathBuf> {
        let local = self
            .path
            .parent()
            .and_then(Path::parent)
            .map(|root| root.join("share/macxvm.png"))?;
        if local.is_file() {
            return Some(local);
        }
        let installed = PathBuf::from("/usr/share/icons/hicolor/256x256/apps/macxvm.png");
        installed.is_file().then_some(installed)
    }

    fn run_owned(&self, args: &[String]) -> Result<String, BackendError> {
        let mut command = Command::new(&self.path);
        if let Some(qemu) = &self.qemu {
            command.env("REIMS_CTL_QEMU", qemu);
        }
        if let Some(icon) = self.window_icon() {
            command.env("REIMS_VGPU_WINDOW_ICON", icon);
        }
        let output = command.args(args).output().map_err(|e| BackendError::Io {
            path: self.path.clone(),
            source: e,
        })?;
        if !output.status.success() {
            return Err(BackendError::Command {
                program: format!("reims-ctl {}", args.join(" ")),
                status: output.status.code(),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            });
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    pub fn list(&self) -> Result<String, BackendError> {
        self.run(&["list"])
    }

    pub fn show(&self, name: &str) -> Result<String, BackendError> {
        self.run(&["show", name])
    }

    pub fn create_owned(&self, name: &str, extra: &[String]) -> Result<String, BackendError> {
        let mut args = vec!["create".to_string(), name.to_string()];
        args.extend_from_slice(extra);
        self.run_owned(&args)
    }

    pub fn start(&self, name: &str) -> Result<String, BackendError> {
        self.run(&["start", name])
    }

    pub fn stop(&self, name: &str) -> Result<String, BackendError> {
        self.run(&["stop", name])
    }

    pub fn stop_force(&self, name: &str) -> Result<String, BackendError> {
        self.run(&["stop", name, "--force"])
    }

    pub fn set_owned(&self, name: &str, assignments: &[String]) -> Result<String, BackendError> {
        let mut args = vec!["set".to_string(), name.to_string()];
        args.extend_from_slice(assignments);
        self.run_owned(&args)
    }

    pub fn usb(
        &self,
        name: Option<&str>,
        add: &[String],
        remove: &[String],
    ) -> Result<String, BackendError> {
        let mut args = vec!["usb".to_string()];
        if let Some(name) = name {
            args.push(name.to_string());
        }
        for device in add {
            args.push("--add".into());
            args.push(device.clone());
        }
        for device in remove {
            args.push("--remove".into());
            args.push(device.clone());
        }
        self.run_owned(&args)
    }

    pub fn doctor(&self) -> Result<String, BackendError> {
        self.run(&["doctor"])
    }

    pub fn gpus(&self) -> Result<String, BackendError> {
        self.run(&["gpus"])
    }
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .map(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn discover_prefers_the_backend_current_tree() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("data/backend/current/bin");
        std::fs::create_dir_all(&bin).unwrap();
        let script = bin.join("reims-ctl");
        std::fs::write(&script, b"#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let paths = Paths::with_roots(dir.path().join("data"), dir.path().join("config"));
        let found = ReimsCtl::discover(&paths).unwrap();
        assert!(found.path().ends_with("backend/current/bin/reims-ctl"));
    }

    #[test]
    fn vm_flags_spell_the_reims_ctl_arguments() {
        let flags = VmFlags {
            cpus: Some(4),
            ssh_port: Some(2222),
            env: vec!["A=1".into()],
            ..VmFlags::default()
        };
        assert_eq!(
            flags.args(),
            ["--cpus", "4", "--ssh-port", "2222", "--env", "A=1"]
        );
    }

    #[test]
    fn wrappers_build_the_expected_arguments() {
        let ctl = ReimsCtl::at(PathBuf::from("/bin/echo"));
        assert_eq!(ctl.run(&["list"]).unwrap().trim(), "list");
        assert_eq!(ctl.start("mac").unwrap().trim(), "start mac");
        assert_eq!(
            ctl.set_owned("mac", &["--memory".into(), "12G".into()])
                .unwrap()
                .trim(),
            "set mac --memory 12G"
        );
    }

    #[test]
    fn the_backend_qemu_is_passed_as_reims_ctl_qemu() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("backend/rev");
        let bin = root.join("bin");
        let qemu = root.join("qemu/bin/qemu-system-x86_64");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::create_dir_all(qemu.parent().unwrap()).unwrap();
        std::fs::write(&qemu, b"").unwrap();

        std::fs::create_dir_all(root.join("share")).unwrap();
        std::fs::write(root.join("share/macxvm.png"), b"png").unwrap();
        let script = bin.join("reims-ctl");
        std::os::unix::fs::symlink("/bin/sh", &script).unwrap();
        let ctl = ReimsCtl::at(script);
        let output = ctl
            .run(&[
                "-c",
                "printf '%s\n%s' \"$REIMS_CTL_QEMU\" \"$REIMS_VGPU_WINDOW_ICON\"",
            ])
            .unwrap();
        assert_eq!(
            output.trim(),
            format!(
                "{}\n{}",
                qemu.display(),
                root.join("share/macxvm.png").display()
            )
        );
    }
}
