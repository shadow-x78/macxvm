// MacXVM - host state paths (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::env;
use std::path::{Path, PathBuf};

use crate::BackendError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    data: PathBuf,
    config: PathBuf,
}

impl Paths {
    pub fn discover() -> Result<Self, BackendError> {
        let home = env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or(BackendError::NoHome)?;
        let data = absolute_xdg("XDG_DATA_HOME", &home, ".local/share");
        let config = absolute_xdg("XDG_CONFIG_HOME", &home, ".config");
        Ok(Self {
            data: data.join("macxvm"),
            config: config.join("macxvm"),
        })
    }

    #[cfg(test)]
    pub fn with_roots(data: PathBuf, config: PathBuf) -> Self {
        Self { data, config }
    }

    pub fn backend_root(&self) -> PathBuf {
        self.data.join("backend")
    }

    pub fn backend_dir(&self, revision: &str) -> PathBuf {
        self.backend_root().join(revision)
    }

    pub fn backend_current(&self) -> PathBuf {
        self.backend_root().join("current")
    }

    pub fn build_sources(&self) -> PathBuf {
        self.backend_root().join("src")
    }

    pub fn staging(&self) -> PathBuf {
        self.backend_root().join("staging")
    }

    pub fn diagnostics_dir(&self) -> PathBuf {
        self.data.join("diagnostics")
    }

    pub fn acceptance_dir(&self) -> PathBuf {
        self.data.join("acceptance")
    }

    pub fn soak_dir(&self) -> PathBuf {
        self.data.join("soak")
    }

    pub fn icons_dir(&self) -> PathBuf {
        self.data.join("icons")
    }

    pub fn app_cache(&self, name: &str) -> PathBuf {
        self.data.join("apps").join(format!("{name}.json"))
    }

    pub fn shares_file(&self) -> PathBuf {
        self.data.join("shares.json")
    }

    pub fn ssh_key(&self) -> PathBuf {
        self.data.join("ssh/id_ed25519")
    }

    pub fn settings_file(&self) -> PathBuf {
        self.config.join("settings.json")
    }

    pub fn provision_marker(&self, name: &str) -> PathBuf {
        self.data.join("provisioned").join(name)
    }
}

pub fn xdg_data_home() -> Option<PathBuf> {
    let home = env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())?;
    Some(absolute_xdg("XDG_DATA_HOME", &home, ".local/share"))
}

fn absolute_xdg(var: &str, home: &Path, fallback: &str) -> PathBuf {
    match env::var_os(var) {
        Some(value) if Path::new(&value).is_absolute() => PathBuf::from(value),
        _ => home.join(fallback),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_paths_live_under_the_data_root() {
        let p = Paths::with_roots(PathBuf::from("/d"), PathBuf::from("/c"));
        assert_eq!(p.backend_root(), PathBuf::from("/d/backend"));
        assert_eq!(p.backend_dir("abc"), PathBuf::from("/d/backend/abc"));
        assert_eq!(p.backend_current(), PathBuf::from("/d/backend/current"));
        assert_eq!(p.settings_file(), PathBuf::from("/c/settings.json"));
        assert_eq!(p.shares_file(), PathBuf::from("/d/shares.json"));
        assert_eq!(p.app_cache("mac"), PathBuf::from("/d/apps/mac.json"));
        assert_eq!(p.ssh_key(), PathBuf::from("/d/ssh/id_ed25519"));
    }

    #[test]
    fn relative_xdg_values_are_ignored() {
        let var = "MACXVM_TEST_RELATIVE_XDG";
        std::env::set_var(var, "relative/path");
        let p = absolute_xdg(var, Path::new("/home/u"), ".local/share");
        std::env::remove_var(var);
        assert_eq!(p, PathBuf::from("/home/u/.local/share"));
    }
}
