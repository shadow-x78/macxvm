// MacXVM - signed self-update (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::fs;
use std::path::Path;

use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};

use crate::manifest::sha256_hex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateManifest {
    pub schema: String,
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub signature: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    #[error("update manifest: {0}")]
    Manifest(String),
    #[error("signature: {0}")]
    Signature(String),
    #[error("artifact hash mismatch: expected {expected}, got {actual}")]
    Hash { expected: String, actual: String },
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
}

impl UpdateManifest {
    pub fn parse(raw: &[u8]) -> Result<Self, UpdateError> {
        let manifest: Self =
            serde_json::from_slice(raw).map_err(|e| UpdateError::Manifest(e.to_string()))?;
        if manifest.schema != "macxvm-update-v1" {
            return Err(UpdateError::Manifest(format!(
                "unknown schema {:?}",
                manifest.schema
            )));
        }
        if manifest.version.is_empty() || manifest.url.is_empty() || manifest.sha256.len() != 64 {
            return Err(UpdateError::Manifest(
                "missing version, url or sha256".into(),
            ));
        }
        Ok(manifest)
    }

    pub fn message(&self) -> String {
        format!("{}\n{}\n{}", self.version, self.url, self.sha256)
    }

    pub fn verify(&self, public_key_hex: &str) -> Result<(), UpdateError> {
        let key = hex::decode(public_key_hex.trim())
            .map_err(|e| UpdateError::Signature(format!("public key: {e}")))?;
        let key: [u8; 32] = key
            .try_into()
            .map_err(|_| UpdateError::Signature("public key must be 32 bytes".into()))?;
        let key = VerifyingKey::from_bytes(&key)
            .map_err(|e| UpdateError::Signature(format!("public key: {e}")))?;
        let signature = hex::decode(self.signature.trim())
            .map_err(|e| UpdateError::Signature(format!("signature: {e}")))?;
        let signature = Signature::from_slice(&signature)
            .map_err(|e| UpdateError::Signature(format!("signature: {e}")))?;
        key.verify_strict(self.message().as_bytes(), &signature)
            .map_err(|e| UpdateError::Signature(e.to_string()))
    }

    pub fn check_hash(&self, bytes: &[u8]) -> Result<(), UpdateError> {
        let actual = sha256_hex(bytes);
        if actual != self.sha256 {
            return Err(UpdateError::Hash {
                expected: self.sha256.clone(),
                actual,
            });
        }
        Ok(())
    }

    pub fn replace_executable(&self, bytes: &[u8], executable: &Path) -> Result<(), UpdateError> {
        self.check_hash(bytes)?;
        let temp = executable.with_extension("new");
        fs::write(&temp, bytes)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&temp)?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&temp, perms)?;
        }
        fs::rename(&temp, executable)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn manifest(signing: &SigningKey) -> UpdateManifest {
        let mut manifest = UpdateManifest {
            schema: "macxvm-update-v1".into(),
            version: "0.2.0".into(),
            url: "file:///tmp/macxvm".into(),
            sha256: sha256_hex(b"payload"),
            signature: String::new(),
            notes: "test".into(),
        };
        manifest.signature = hex::encode(signing.sign(manifest.message().as_bytes()).to_bytes());
        manifest
    }

    #[test]
    fn a_signed_manifest_verifies_and_a_tampered_one_fails() {
        let signing = SigningKey::from_bytes(&[7u8; 32]);
        let public = hex::encode(signing.verifying_key().to_bytes());
        let mut manifest = manifest(&signing);
        manifest.verify(&public).unwrap();
        manifest.version = "9.9.9".into();
        assert!(manifest.verify(&public).is_err());
    }

    #[test]
    fn the_artifact_hash_is_checked() {
        let signing = SigningKey::from_bytes(&[7u8; 32]);
        let manifest = manifest(&signing);
        manifest.check_hash(b"payload").unwrap();
        assert!(manifest.check_hash(b"other").is_err());
    }
}
