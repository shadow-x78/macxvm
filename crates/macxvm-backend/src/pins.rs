// MacXVM - pinned backend revisions (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use serde::{Deserialize, Serialize};

use crate::BackendError;

pub const EMBEDDED_PINS: &str = include_str!("../../../third_party/revisions.toml");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pins {
    pub schema: String,
    pub reims_vgpu: ComponentPin,
    pub qemu: ComponentPin,
    pub metal2vulkan: ComponentPin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComponentPin {
    pub repo: String,
    pub commit: String,
    pub license: String,
    #[serde(default)]
    pub patches: Vec<String>,
    #[serde(default)]
    pub notes: String,
}

impl Pins {
    pub fn embedded() -> Result<Self, BackendError> {
        Self::parse(EMBEDDED_PINS)
    }

    pub fn parse(raw: &str) -> Result<Self, BackendError> {
        let pins: Pins = toml::from_str(raw).map_err(|e| BackendError::Pins(e.to_string()))?;
        pins.validate()?;
        Ok(pins)
    }

    pub fn validate(&self) -> Result<(), BackendError> {
        if self.schema != "macxvm-pins-v1" {
            return Err(BackendError::Pins(format!(
                "unknown pins schema {:?}",
                self.schema
            )));
        }
        for (name, pin) in self.build_components() {
            if pin.commit.len() != 40 || !pin.commit.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(BackendError::Pins(format!(
                    "{name} is not pinned to a 40-character commit"
                )));
            }
            if pin.repo.is_empty() {
                return Err(BackendError::Pins(format!("{name} has no repository")));
            }
        }
        Ok(())
    }

    pub fn build_components(&self) -> [(&'static str, &ComponentPin); 3] {
        [
            ("reims-vgpu", &self.reims_vgpu),
            ("qemu", &self.qemu),
            ("metal2vulkan", &self.metal2vulkan),
        ]
    }

    pub fn short_revision(&self) -> String {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        for (_, pin) in self.build_components() {
            hasher.update(pin.commit.as_bytes());
        }
        hex::encode(hasher.finalize())[..12].to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_pins_are_immutable_and_well_formed() {
        let pins = Pins::embedded().expect("embedded pins parse");
        assert_eq!(pins.schema, "macxvm-pins-v1");
        assert_eq!(pins.qemu.commit, "4571bc5fecb039e8cfd6837e077810fbe074e11b");
        assert_eq!(
            pins.reims_vgpu.commit,
            "3731afd9b13416a24f74ec27a90b3913aef2dcc0"
        );
        assert_eq!(pins.reims_vgpu.patches.len(), 4);
        assert_eq!(pins.qemu.patches.len(), 3);
        assert_eq!(pins.metal2vulkan.patches.len(), 2);
        assert_eq!(pins.short_revision(), "818b2765a329");
    }

    #[test]
    fn a_mutable_build_pin_is_refused() {
        let mut pins = Pins::embedded().unwrap();
        pins.qemu.commit = "main".into();
        assert!(pins.validate().is_err());
    }

    #[test]
    fn unknown_schema_is_refused() {
        let mut pins = Pins::embedded().unwrap();
        pins.schema = "macxvm-pins-v2".into();
        assert!(pins.validate().is_err());
    }
}
