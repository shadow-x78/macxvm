// MacXVM - reims-ctl VM filesystem contract (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::BackendError;

pub const QMP_FILE: &str = "qmp.sock";
pub const VNC_FILE: &str = "vnc.sock";
pub const PID_FILE: &str = "qemu.pid";
pub const VM_CONFIG: &str = "vm.toml";

const SOCKET_PATH_MAX: usize = 100;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recovery {
    pub running: bool,
    pub cleaned: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VmPaths {
    pub name: String,
    pub dir: PathBuf,
    pub qmp_socket: PathBuf,
    pub vnc_socket: PathBuf,
    pub daemon_control: PathBuf,
    pub daemon_frames: PathBuf,
    pub daemon_pid: PathBuf,
    pub daemon_log: PathBuf,
    pub pidfile: PathBuf,
    pub qemu_log: PathBuf,
    pub serial_log: PathBuf,
}

impl VmPaths {
    pub fn discover(name: &str) -> Result<Self, BackendError> {
        let dir = vm_dir(name);
        if !dir.is_dir() {
            return Err(BackendError::VmNotFound(name.to_string()));
        }
        Ok(Self::from_dir(name, dir))
    }

    pub fn from_dir(name: &str, dir: PathBuf) -> Self {
        let runtime = runtime_dir();
        let short = short_runtime_dir();
        Self {
            name: name.to_string(),
            qmp_socket: socket_in(&dir, name, QMP_FILE, &runtime, &short),
            vnc_socket: socket_in(&dir, name, VNC_FILE, &runtime, &short),
            daemon_control: socket_in(&dir, name, "daemon-control.sock", &runtime, &short),
            daemon_frames: socket_in(&dir, name, "daemon-frames.sock", &runtime, &short),
            daemon_pid: dir.join("daemon.pid"),
            daemon_log: dir.join("logs/daemon.log"),
            pidfile: dir.join(PID_FILE),
            qemu_log: dir.join("logs/qemu.log"),
            serial_log: dir.join("logs/serial.log"),
            dir,
        }
    }

    pub fn is_running(&self) -> bool {
        self.pid().is_some_and(pid_alive)
    }

    pub fn daemon_pid(&self) -> Option<i32> {
        let raw = std::fs::read_to_string(&self.daemon_pid).ok()?;
        raw.trim().parse().ok()
    }

    pub fn reconcile(&self) -> Result<Recovery, BackendError> {
        let running = self.is_running();
        if running {
            return Ok(Recovery {
                running,
                cleaned: Vec::new(),
            });
        }
        let daemon_alive = self.daemon_pid().is_some_and(pid_alive);
        let mut cleaned = Vec::new();
        for path in [&self.qmp_socket, &self.vnc_socket, &self.pidfile] {
            remove_stale(path, &mut cleaned)?;
        }
        if !daemon_alive {
            for path in [&self.daemon_control, &self.daemon_frames, &self.daemon_pid] {
                remove_stale(path, &mut cleaned)?;
            }
        }
        Ok(Recovery { running, cleaned })
    }

    pub fn pid(&self) -> Option<i32> {
        let raw = std::fs::read_to_string(&self.pidfile).ok()?;
        raw.trim().parse().ok()
    }

    pub fn ssh_port(&self) -> Option<u16> {
        let raw = std::fs::read_to_string(self.dir.join(VM_CONFIG)).ok()?;
        let value: toml::Value = toml::from_str(&raw).ok()?;
        value
            .get("network")?
            .get("ssh_port")?
            .as_integer()
            .and_then(|port| u16::try_from(port).ok())
            .filter(|port| *port != 0)
    }
}

#[derive(Debug, Deserialize)]
struct Registry {
    #[serde(default, rename = "vm")]
    vms: Vec<RegistryEntry>,
}

#[derive(Debug, Deserialize)]
struct RegistryEntry {
    name: String,
    dir: PathBuf,
}

fn vm_dir(name: &str) -> PathBuf {
    if let Ok(raw) = std::fs::read_to_string(config_dir().join("vms.toml")) {
        if let Ok(registry) = toml::from_str::<Registry>(&raw) {
            if let Some(entry) = registry.vms.into_iter().find(|v| v.name == name) {
                return entry.dir;
            }
        }
    }
    data_dir().join("vms").join(name)
}

pub fn data_dir() -> PathBuf {
    if let Some(value) = std::env::var_os("REIMS_CTL_DATA_DIR") {
        return PathBuf::from(value);
    }
    xdg("XDG_DATA_HOME", ".local/share").join("reims-ctl")
}

pub fn config_dir() -> PathBuf {
    if let Some(value) = std::env::var_os("REIMS_CTL_CONFIG_DIR") {
        return PathBuf::from(value);
    }
    xdg("XDG_CONFIG_HOME", ".config").join("reims-ctl")
}

fn xdg(var: &str, fallback: &str) -> PathBuf {
    match std::env::var_os(var) {
        Some(value) if Path::new(&value).is_absolute() => PathBuf::from(value),
        _ => home().join(fallback),
    }
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

fn runtime_dir() -> PathBuf {
    if let Some(value) = std::env::var_os("XDG_RUNTIME_DIR") {
        if Path::new(&value).is_absolute() {
            return PathBuf::from(value).join("reims-ctl");
        }
    }
    let tmp = std::env::var_os("TMPDIR").unwrap_or_else(|| "/tmp".into());
    PathBuf::from(tmp).join(format!("reims-ctl-{}", uid()))
}

fn short_runtime_dir() -> PathBuf {
    PathBuf::from(format!("/tmp/reims-ctl-{}", uid()))
}

fn uid() -> u32 {
    unsafe { libc::getuid() }
}

fn socket_in(dir: &Path, name: &str, file: &str, runtime: &Path, short: &Path) -> PathBuf {
    let own = dir.join(file);
    if own.as_os_str().len() < SOCKET_PATH_MAX {
        return own;
    }
    let named = runtime.join(format!("{name}.{file}"));
    if named.as_os_str().len() <= SOCKET_PATH_MAX + 3 {
        return named;
    }
    let hash = fnv1a(name.as_bytes());
    let hashed = runtime.join(format!("{hash:016x}.{file}"));
    if hashed.as_os_str().len() <= SOCKET_PATH_MAX + 3 {
        return hashed;
    }
    short.join(format!("{hash:016x}.{file}"))
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn remove_stale(path: &Path, cleaned: &mut Vec<PathBuf>) -> Result<(), BackendError> {
    match std::fs::remove_file(path) {
        Ok(()) => {
            cleaned.push(path.to_path_buf());
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(BackendError::Io {
            path: path.to_path_buf(),
            source: e,
        }),
    }
}

fn pid_alive(pid: i32) -> bool {
    if pid <= 0 {
        return false;
    }
    Path::new("/proc").join(pid.to_string()).is_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_vm_dirs_keep_sockets_beside_the_vm() {
        let dir = tempfile::tempdir().unwrap();
        let vm = VmPaths::from_dir("mac", dir.path().to_path_buf());
        assert_eq!(vm.qmp_socket, dir.path().join("qmp.sock"));
        assert_eq!(vm.vnc_socket, dir.path().join("vnc.sock"));
        assert_eq!(vm.daemon_control, dir.path().join("daemon-control.sock"));
        assert_eq!(vm.daemon_frames, dir.path().join("daemon-frames.sock"));
        assert_eq!(vm.pidfile, dir.path().join("qemu.pid"));
    }

    #[test]
    fn a_long_vm_dir_moves_the_sockets_to_the_runtime_dir() {
        let dir = tempfile::tempdir().unwrap();
        let long = dir.path().join("n".repeat(90));
        let vm = VmPaths::from_dir("mac", long);
        assert!(!vm.qmp_socket.starts_with(dir.path()));
        assert!(vm.qmp_socket.to_string_lossy().ends_with("mac.qmp.sock"));
        assert!(vm.vnc_socket.to_string_lossy().ends_with("mac.vnc.sock"));
    }

    #[test]
    fn ssh_port_is_read_from_vm_toml() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(VM_CONFIG), "[network]\nssh_port = 2222\n").unwrap();
        let vm = VmPaths::from_dir("mac", dir.path().to_path_buf());
        assert_eq!(vm.ssh_port(), Some(2222));
    }

    #[test]
    fn a_zero_ssh_port_means_no_forward() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(VM_CONFIG), "[network]\nssh_port = 0\n").unwrap();
        let vm = VmPaths::from_dir("mac", dir.path().to_path_buf());
        assert_eq!(vm.ssh_port(), None);
    }

    #[test]
    fn reconcile_removes_stale_sockets_and_pidfile() {
        let dir = tempfile::tempdir().unwrap();
        for name in [
            "qmp.sock",
            "vnc.sock",
            "daemon-control.sock",
            "daemon-frames.sock",
        ] {
            std::fs::write(dir.path().join(name), b"x").unwrap();
        }
        std::fs::write(dir.path().join("qemu.pid"), "999999").unwrap();
        std::fs::write(dir.path().join("daemon.pid"), "999998").unwrap();
        let vm = VmPaths::from_dir("mac", dir.path().to_path_buf());
        let recovery = vm.reconcile().unwrap();
        assert!(!recovery.running);
        assert_eq!(recovery.cleaned.len(), 6);
        assert!(!dir.path().join("qmp.sock").exists());
        assert!(!dir.path().join("daemon-frames.sock").exists());
        assert!(!dir.path().join("qemu.pid").exists());
    }

    #[test]
    fn reconcile_never_removes_a_running_qemu() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("qmp.sock"), b"x").unwrap();
        std::fs::write(dir.path().join("qemu.pid"), std::process::id().to_string()).unwrap();
        let vm = VmPaths::from_dir("mac", dir.path().to_path_buf());
        let recovery = vm.reconcile().unwrap();
        assert!(recovery.running);
        assert!(recovery.cleaned.is_empty());
        assert!(dir.path().join("qmp.sock").exists());
    }

    #[test]
    fn a_live_daemon_keeps_its_sockets_when_qemu_is_gone() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("qmp.sock"), b"x").unwrap();
        std::fs::write(dir.path().join("daemon-control.sock"), b"x").unwrap();
        std::fs::write(
            dir.path().join("daemon.pid"),
            std::process::id().to_string(),
        )
        .unwrap();
        let vm = VmPaths::from_dir("mac", dir.path().to_path_buf());
        let recovery = vm.reconcile().unwrap();
        assert!(recovery.cleaned.contains(&dir.path().join("qmp.sock")));
        assert!(dir.path().join("daemon-control.sock").exists());
    }

    #[test]
    fn a_missing_vm_is_named() {
        assert!(matches!(
            VmPaths::discover("definitely-not-a-vm-macxvm-test"),
            Err(BackendError::VmNotFound(name)) if name == "definitely-not-a-vm-macxvm-test"
        ));
    }

    #[test]
    fn fnv_matches_the_reims_ctl_rule() {
        assert_eq!(fnv1a(b"mac"), 0x080f_6619_176d_43a8);
        assert_eq!(fnv1a(b"mac2"), 0x1f6e_16a2_cea9_deae);
    }
}
