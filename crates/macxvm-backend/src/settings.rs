// MacXVM - user preferences (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::BackendError;

pub const SETTINGS_SCHEMA: &str = "macxvm-settings-v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserSettings {
    pub schema: String,
    pub vm: String,
    pub pause_idle: bool,
    pub idle_pause_after: u64,
    pub idle_stop_after: u64,
    pub start_at_login: bool,
    pub super_is_command: bool,
    #[serde(default)]
    pub shared_folder: Option<String>,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            schema: SETTINGS_SCHEMA.into(),
            vm: crate::DEFAULT_VM.into(),
            pause_idle: true,
            idle_pause_after: 60,
            idle_stop_after: 900,
            start_at_login: false,
            super_is_command: true,
            shared_folder: None,
        }
    }
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn valid_vm_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

#[derive(Debug, Clone)]
pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn for_paths(paths: &crate::Paths) -> Self {
        Self::new(paths.settings_file())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> UserSettings {
        let Ok(raw) = fs::read(&self.path) else {
            return UserSettings::default();
        };
        let Ok(settings) = serde_json::from_slice::<UserSettings>(&raw) else {
            return UserSettings::default();
        };
        if settings.schema == SETTINGS_SCHEMA {
            settings
        } else {
            UserSettings::default()
        }
    }

    pub fn save(&self, settings: &UserSettings) -> Result<(), BackendError> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|e| BackendError::Io {
                path: parent.to_path_buf(),
                source: e,
            })?;
        }
        let tmp = self.path.with_extension("json.tmp");
        fs::write(
            &tmp,
            serde_json::to_vec_pretty(settings)
                .map_err(|e| BackendError::Manifest(e.to_string()))?,
        )
        .map_err(|e| BackendError::Io {
            path: tmp.clone(),
            source: e,
        })?;
        fs::rename(&tmp, &self.path).map_err(|e| BackendError::Io {
            path: self.path.clone(),
            source: e,
        })?;
        Ok(())
    }

    pub fn autostart_path(&self) -> Option<PathBuf> {
        let config = self.path.parent()?;
        let root = config.parent()?;
        Some(root.join("autostart/macxvm.desktop"))
    }

    pub fn apply_autostart(&self, settings: &UserSettings) -> Result<(), BackendError> {
        let Some(path) = self.autostart_path() else {
            return Ok(());
        };
        if settings.start_at_login && !valid_vm_name(&settings.vm) {
            return Err(BackendError::Settings(format!(
                "invalid VM name {:?} for autostart",
                settings.vm
            )));
        }
        if !settings.start_at_login {
            if path.exists() {
                fs::remove_file(&path).map_err(|e| BackendError::Io {
                    path: path.clone(),
                    source: e,
                })?;
            }
            return Ok(());
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| BackendError::Io {
                path: parent.to_path_buf(),
                source: e,
            })?;
        }
        let binary = crate::find_binary(crate::CLI_BINARY)
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| crate::CLI_BINARY.to_string());
        let binary = shell_quote(&binary);
        let entry = format!(
            "[Desktop Entry]\nType=Application\nName=MacXVM\nComment=Start the macOS VM and desktop\nExec=sh -c \"{binary} start {vm} && {binary} desktop {vm}\"\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
            vm = settings.vm
        );
        fs::write(&path, entry).map_err(|e| BackendError::Io { path, source: e })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_and_default_on_missing() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(dir.path().join("macxvm/settings.json"));
        let mut settings = store.load();
        assert!(settings.pause_idle);
        settings.pause_idle = false;
        settings.super_is_command = false;
        settings.idle_stop_after = 1200;
        store.save(&settings).unwrap();
        let loaded = store.load();
        assert!(!loaded.pause_idle);
        assert!(!loaded.super_is_command);
        assert_eq!(loaded.idle_stop_after, 1200);
    }

    #[test]
    fn autostart_is_written_and_removed() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(dir.path().join("macxvm/settings.json"));
        let mut settings = UserSettings {
            start_at_login: true,
            ..UserSettings::default()
        };
        store.apply_autostart(&settings).unwrap();
        let path = store.autostart_path().unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains(" start mac"));
        assert!(text.contains(" desktop mac"));
        settings.start_at_login = false;
        store.apply_autostart(&settings).unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn an_unsafe_vm_name_is_not_written_to_autostart() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(dir.path().join("macxvm/settings.json"));
        let settings = UserSettings {
            start_at_login: true,
            vm: "mac; rm -rf ~".into(),
            ..UserSettings::default()
        };
        assert!(store.apply_autostart(&settings).is_err());
        assert!(!store.autostart_path().unwrap().exists());
    }

    #[test]
    fn an_unknown_schema_falls_back_to_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "{\"schema\":\"other\"}").unwrap();
        let store = SettingsStore::new(path);
        assert_eq!(store.load(), UserSettings::default());
    }
}
