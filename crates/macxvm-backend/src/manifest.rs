// MacXVM - backend build manifest (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::pins::Pins;
use crate::BackendError;

pub const MANIFEST_NAME: &str = "manifest.json";
pub const MANIFEST_SCHEMA: &str = "macxvm-backend-v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub schema: String,
    pub backend: String,
    pub revision: String,
    pub created_at: u64,
    pub components: Vec<ComponentRecord>,
    pub build_commands: Vec<String>,
    pub notices: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentRecord {
    pub name: String,
    pub repo: String,
    pub commit: String,
    pub license: String,
    pub patches: Vec<PatchRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatchRecord {
    pub path: String,
    pub sha256: String,
}

impl Manifest {
    pub fn for_pins(pins: &Pins, build_commands: Vec<String>) -> Result<Self, BackendError> {
        let mut components = Vec::new();
        for (name, pin) in pins.build_components() {
            let mut patches = Vec::new();
            for path in &pin.patches {
                let patch = crate::patches::get(path).ok_or_else(|| {
                    BackendError::Manifest(format!("missing embedded patch {path}"))
                })?;
                patches.push(PatchRecord {
                    path: path.clone(),
                    sha256: sha256_hex(patch.content.as_bytes()),
                });
            }
            components.push(ComponentRecord {
                name: name.to_string(),
                repo: pin.repo.clone(),
                commit: pin.commit.clone(),
                license: pin.license.clone(),
                patches,
            });
        }
        let notices = pins
            .build_components()
            .into_iter()
            .map(|(name, pin)| format!("{name}: {}", pin.license))
            .collect();
        Ok(Self {
            schema: MANIFEST_SCHEMA.to_string(),
            backend: pins.short_revision(),
            revision: pins.short_revision(),
            created_at: crate::unix_now(),
            components,
            build_commands,
            notices,
        })
    }

    pub fn write(&self, root: &Path) -> Result<PathBuf, BackendError> {
        fs::create_dir_all(root).map_err(|e| BackendError::Io {
            path: root.to_path_buf(),
            source: e,
        })?;
        let path = root.join(MANIFEST_NAME);
        let raw =
            serde_json::to_vec_pretty(self).map_err(|e| BackendError::Manifest(e.to_string()))?;
        fs::write(&path, raw).map_err(|e| BackendError::Io {
            path: path.clone(),
            source: e,
        })?;
        Ok(path)
    }

    pub fn read(root: &Path) -> Result<Self, BackendError> {
        let path = root.join(MANIFEST_NAME);
        let raw = fs::read(&path).map_err(|e| BackendError::Io {
            path: path.clone(),
            source: e,
        })?;
        let manifest: Self =
            serde_json::from_slice(&raw).map_err(|e| BackendError::Manifest(e.to_string()))?;
        if manifest.schema != MANIFEST_SCHEMA {
            return Err(BackendError::Manifest(format!(
                "unknown manifest schema {:?}",
                manifest.schema
            )));
        }
        Ok(manifest)
    }

    pub fn verify(&self) -> Result<(), BackendError> {
        for component in &self.components {
            for patch in &component.patches {
                let embedded = crate::patches::get(&patch.path).ok_or_else(|| {
                    BackendError::Manifest(format!("missing embedded patch {}", patch.path))
                })?;
                let digest = sha256_hex(embedded.content.as_bytes());
                if digest != patch.sha256 {
                    return Err(BackendError::Manifest(format!(
                        "patch {} does not match the manifest hash",
                        patch.path
                    )));
                }
            }
        }
        Ok(())
    }

    pub fn assert_pinned(&self, pins: &Pins) -> Result<(), BackendError> {
        for (name, pin) in pins.build_components() {
            let component = self
                .components
                .iter()
                .find(|c| c.name == name)
                .ok_or_else(|| BackendError::Manifest(format!("{name} is not in the manifest")))?;
            if component.commit != pin.commit {
                return Err(BackendError::Manifest(format!(
                    "{name} is {}, expected {}",
                    component.commit, pin.commit
                )));
            }
            let recorded: Vec<&str> = component.patches.iter().map(|p| p.path.as_str()).collect();
            let expected: Vec<&str> = pin.patches.iter().map(String::as_str).collect();
            if recorded != expected {
                return Err(BackendError::Manifest(format!(
                    "{name} has a different patch list than the pins"
                )));
            }
        }
        Ok(())
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_manifest_records_every_pin_and_patch() {
        let pins = Pins::embedded().unwrap();
        let manifest = Manifest::for_pins(&pins, vec!["cargo xtask dist".into()]).unwrap();
        assert_eq!(manifest.schema, MANIFEST_SCHEMA);
        assert_eq!(manifest.components.len(), 3);
        assert!(manifest.verify().is_ok());
        assert!(manifest.assert_pinned(&pins).is_ok());
        assert_eq!(
            manifest
                .components
                .iter()
                .find(|c| c.name == "qemu")
                .unwrap()
                .patches
                .len(),
            3
        );
    }

    #[test]
    fn a_changed_patch_hash_is_refused() {
        let pins = Pins::embedded().unwrap();
        let mut manifest = Manifest::for_pins(&pins, Vec::new()).unwrap();
        manifest.components[0].patches[0].sha256 = "0".repeat(64);
        assert!(manifest.verify().is_err());
    }

    #[test]
    fn manifest_round_trips_through_disk() {
        let pins = Pins::embedded().unwrap();
        let manifest = Manifest::for_pins(&pins, vec!["make".into()]).unwrap();
        let dir = tempfile::tempdir().unwrap();
        manifest.write(dir.path()).unwrap();
        let read = Manifest::read(dir.path()).unwrap();
        assert_eq!(read.revision, manifest.revision);
        assert_eq!(read.components, manifest.components);
    }
}
