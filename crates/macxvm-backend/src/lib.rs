// MacXVM - backend discovery, pins, build and manifest (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::path::PathBuf;

pub mod build;
pub mod camera;
pub mod manifest;
pub mod ops;
pub mod patches;
pub mod paths;
pub mod pins;
pub mod reims;
pub mod settings;
pub mod time;
pub mod update;
pub mod vm;

pub use build::{BuildOptions, BuildPlan};
pub use manifest::{Manifest, MANIFEST_NAME};
pub use paths::Paths;
pub use pins::{ComponentPin, Pins};
pub use reims::ReimsCtl;
pub use settings::{SettingsStore, UserSettings};
pub use time::unix_now;
pub use update::{UpdateError, UpdateManifest};
pub use vm::{Recovery, VmPaths};

pub const CLI_BINARY: &str = "macxvm";
pub const DAEMON_BINARY: &str = "macxvm-daemon";
pub const DEFAULT_SSH_USER: &str = "macxvm";
pub const DEFAULT_VM: &str = "mac";

pub fn find_binary(name: &str) -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let candidate = parent.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

#[derive(Debug, thiserror::Error)]
pub enum BackendError {
    #[error("HOME is not set")]
    NoHome,
    #[error("pinned revisions: {0}")]
    Pins(String),
    #[error("backend manifest: {0}")]
    Manifest(String),
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("command failed ({status:?}): {program}: {stderr}")]
    Command {
        program: String,
        status: Option<i32>,
        stderr: String,
    },
    #[error("reims-ctl is not installed; run `macxvm backend build`")]
    ReimsCtlMissing,
    #[error("no current backend; run `macxvm backend build`")]
    BackendMissing,
    #[error("VM {0} does not exist in the reims-ctl registry")]
    VmNotFound(String),
    #[error("settings: {0}")]
    Settings(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backend {
    pub root: PathBuf,
}

impl Backend {
    pub fn current(paths: &Paths) -> Result<Self, BackendError> {
        let current = paths.backend_current();
        let root = std::fs::canonicalize(&current).map_err(|_| BackendError::BackendMissing)?;
        if !root.join(MANIFEST_NAME).is_file() {
            return Err(BackendError::Manifest(format!(
                "{} has no {}",
                root.display(),
                MANIFEST_NAME
            )));
        }
        Ok(Self { root })
    }

    pub fn at(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn qemu(&self) -> PathBuf {
        self.root.join("qemu/bin/qemu-system-x86_64")
    }

    pub fn manifest(&self) -> Result<Manifest, BackendError> {
        Manifest::read(&self.root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_paths_are_stable() {
        let b = Backend::at(PathBuf::from("/b/rev"));
        assert!(b.qemu().ends_with("qemu/bin/qemu-system-x86_64"));
    }
}
