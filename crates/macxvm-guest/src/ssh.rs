// MacXVM - SSH transport to the guest (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::GuestError;

pub fn public_path(path: &Path) -> PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(".pub");
    PathBuf::from(value)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshTarget {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub key: PathBuf,
}

impl SshTarget {
    pub fn loopback(port: u16, user: &str, key: PathBuf) -> Self {
        Self {
            host: "127.0.0.1".into(),
            port,
            user: user.to_string(),
            key,
        }
    }

    fn command(&self) -> Command {
        let mut command = Command::new("ssh");
        command
            .arg("-i")
            .arg(&self.key)
            .arg("-p")
            .arg(self.port.to_string())
            .args([
                "-o",
                "BatchMode=yes",
                "-o",
                "StrictHostKeyChecking=accept-new",
                "-o",
                "ConnectTimeout=10",
                "-o",
                "LogLevel=ERROR",
            ])
            .arg(format!("{}@{}", self.user, self.host));
        command
    }

    pub fn run_command(&self, command: &str) -> Result<String, GuestError> {
        if !self.key.is_file() {
            return Err(GuestError::Ssh(format!(
                "SSH key {} does not exist",
                self.key.display()
            )));
        }
        let output = self
            .command()
            .arg(command)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| GuestError::Ssh(format!("cannot run ssh: {e}")))?;
        if !output.status.success() {
            return Err(GuestError::Ssh(format!(
                "ssh exited {}: {}",
                output.status.code().unwrap_or(-1),
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    pub fn copy_to(&self, local: &Path, remote: &str) -> Result<(), GuestError> {
        if !local.is_file() {
            return Err(GuestError::Ssh(format!(
                "{} is not a file",
                local.display()
            )));
        }
        let output = Command::new("scp")
            .arg("-i")
            .arg(&self.key)
            .arg("-P")
            .arg(self.port.to_string())
            .args([
                "-o",
                "BatchMode=yes",
                "-o",
                "StrictHostKeyChecking=accept-new",
                "-o",
                "LogLevel=ERROR",
            ])
            .arg(local)
            .arg(format!("{}@{}:{remote}", self.user, self.host))
            .output()
            .map_err(|e| GuestError::Ssh(format!("cannot run scp: {e}")))?;
        if !output.status.success() {
            return Err(GuestError::Ssh(format!(
                "scp exited {}: {}",
                output.status.code().unwrap_or(-1),
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        Ok(())
    }

    pub fn run_script(&self, script: &str) -> Result<String, GuestError> {
        if !self.key.is_file() {
            return Err(GuestError::Ssh(format!(
                "SSH key {} does not exist",
                self.key.display()
            )));
        }
        let mut child = self
            .command()
            .arg("sh -s")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| GuestError::Ssh(format!("cannot run ssh: {e}")))?;
        if let Some(stdin) = child.stdin.take() {
            let mut stdin = stdin;
            stdin
                .write_all(script.as_bytes())
                .map_err(|e| GuestError::Ssh(format!("cannot send the script: {e}")))?;
        }
        let output = child
            .wait_with_output()
            .map_err(|e| GuestError::Ssh(format!("ssh failed: {e}")))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(GuestError::Ssh(format!(
                "ssh exited {}: {}",
                output.status.code().unwrap_or(-1),
                stderr.trim()
            )));
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }
}

pub fn ensure_keypair(path: &Path) -> Result<String, GuestError> {
    let public = public_path(path);
    if !public.is_file() {
        if path.is_file() {
            let output = Command::new("ssh-keygen")
                .args(["-y", "-f"])
                .arg(path)
                .output()
                .map_err(|e| GuestError::Ssh(format!("cannot run ssh-keygen: {e}")))?;
            if !output.status.success() {
                return Err(GuestError::Ssh(format!(
                    "ssh-keygen -y exited {}: {}",
                    output.status.code().unwrap_or(-1),
                    String::from_utf8_lossy(&output.stderr).trim()
                )));
            }
            fs::write(&public, &output.stdout)?;
        } else {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let output = Command::new("ssh-keygen")
                .args(["-t", "ed25519", "-N", "", "-C", "macxvm", "-f"])
                .arg(path)
                .output()
                .map_err(|e| GuestError::Ssh(format!("cannot run ssh-keygen: {e}")))?;
            if !output.status.success() {
                return Err(GuestError::Ssh(format!(
                    "ssh-keygen exited {}: {}",
                    output.status.code().unwrap_or(-1),
                    String::from_utf8_lossy(&output.stderr).trim()
                )));
            }
        }
    }
    Ok(fs::read_to_string(public)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_key_is_reported_before_spawning_ssh() {
        let target = SshTarget {
            host: "127.0.0.1".into(),
            port: 2222,
            user: "macxvm".into(),
            key: PathBuf::from("/definitely/missing/key"),
        };
        let error = target.run_script("true").unwrap_err();
        assert!(error.to_string().contains("does not exist"));
    }

    #[test]
    fn a_keypair_is_generated_once() {
        let dir = tempfile::tempdir().unwrap();
        let key = dir.path().join("ssh/id_ed25519");
        let public = ensure_keypair(&key).unwrap();
        assert!(public.starts_with("ssh-ed25519 "));
        let again = ensure_keypair(&key).unwrap();
        assert_eq!(public, again);
        assert!(key.is_file());
    }
}
