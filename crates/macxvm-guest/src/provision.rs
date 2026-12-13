// MacXVM - guest provisioning script (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use crate::jxa::WINDOW_LIST_SCRIPT;
use crate::shell::quote;
use crate::GuestError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvisionConfig {
    pub guest_user: String,
    pub public_key: String,
    pub password: Option<String>,
    pub create_user: bool,
    pub auto_login: bool,
}

pub fn validate(config: &ProvisionConfig) -> Result<(), GuestError> {
    if config.guest_user.is_empty() {
        return Err(GuestError::Provision("the guest user is empty".into()));
    }
    if config.create_user && config.password.is_none() {
        return Err(GuestError::Provision(
            "creating the guest user needs --password".into(),
        ));
    }
    let key = config.public_key.trim();
    if !(key.starts_with("ssh-")
        || key.starts_with("ecdsa-")
        || key.starts_with("sk-ssh-")
        || key.starts_with("sk-ecdsa-"))
    {
        return Err(GuestError::Provision(
            "the public key does not look like an authorized_keys line".into(),
        ));
    }
    Ok(())
}

pub const PROVISION_OK_MARKER: &str = "MACXVM_PROVISION_OK";

pub fn script(config: &ProvisionConfig) -> Result<String, GuestError> {
    validate(config)?;
    let user = quote(&config.guest_user);
    let key = quote(config.public_key.trim());
    let mut out = String::from("set -eu\n");
    out.push_str(&format!("GUEST={user}\n"));
    if config.create_user {
        let password = quote(config.password.as_deref().unwrap_or_default());
        out.push_str("[ -n \"$GUEST\" ] || { echo 'empty user' >&2; exit 1; }\n");
        out.push_str("if ! id -u \"$GUEST\" >/dev/null 2>&1; then\n");
        out.push_str(&format!(
            "  sudo sysadminctl -addUser \"$GUEST\" -password {password} -admin\n"
        ));
        out.push_str("fi\n");
    }
    out.push_str("sudo mkdir -p \"/Users/$GUEST/.ssh\"\n");
    out.push_str(&format!(
        "printf '%s\\n' {key} | sudo tee -a \"/Users/$GUEST/.ssh/authorized_keys\" >/dev/null\n"
    ));
    out.push_str("sudo chown -R \"$GUEST\":staff \"/Users/$GUEST/.ssh\"\n");
    out.push_str("sudo chmod 700 \"/Users/$GUEST/.ssh\"\n");
    out.push_str("sudo chmod 600 \"/Users/$GUEST/.ssh/authorized_keys\"\n");
    out.push_str("sudo systemsetup -setremotelogin on\n");
    out.push_str(
        "printf '%s\\n' \"$GUEST ALL=(ALL) NOPASSWD:ALL\" | sudo tee /etc/sudoers.d/macxvm >/dev/null\n",
    );
    out.push_str("sudo chmod 440 /etc/sudoers.d/macxvm\n");
    out.push_str("sudo visudo -cf /etc/sudoers.d/macxvm\n");
    if config.auto_login {
        out.push_str(
            "sudo defaults write /Library/Preferences/com.apple.loginwindow autoLoginUser \"$GUEST\"\n",
        );
    }
    out.push_str("sudo pmset -a sleep 0 disksleep 0 displaysleep 0\n");
    out.push_str(
        "if [ -f \"/System/Library/Desktop Pictures/Solid Colors/White.png\" ]; then\n  sudo -u \"$GUEST\" osascript -e 'tell application \"System Events\" to set picture of every desktop to \"/System/Library/Desktop Pictures/Solid Colors/White.png\"' || true\nfi\n",
    );
    out.push_str(
        "sudo -u \"$GUEST\" mkdir -p \"/Users/$GUEST/Library/Application Support/MacXVM\"\n",
    );
    out.push_str(&format!(
        "sudo -u \"$GUEST\" tee \"/Users/$GUEST/Library/Application Support/MacXVM/windows.js\" >/dev/null <<'MACXVM_JXA'\n{script}\nMACXVM_JXA\n",
        script = WINDOW_LIST_SCRIPT.trim()
    ));
    out.push_str(&format!("echo {PROVISION_OK_MARKER}\n"));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ProvisionConfig {
        ProvisionConfig {
            guest_user: "macxvm".into(),
            public_key: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA example".into(),
            password: Some("secret".into()),
            create_user: true,
            auto_login: true,
        }
    }

    #[test]
    fn the_script_enables_remote_login_and_installs_the_key() {
        let script = script(&config()).unwrap();
        assert!(script.contains("sysadminctl -addUser"));
        assert!(script.contains("systemsetup -setremotelogin on"));
        assert!(script.contains("authorized_keys"));
        assert!(script.contains("NOPASSWD:ALL"));
        assert!(script.contains("autoLoginUser"));
        assert!(script.contains("pmset -a sleep 0"));
        assert!(script.contains(PROVISION_OK_MARKER));
        assert!(script.contains("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA example"));
    }

    #[test]
    fn creating_a_user_needs_a_password() {
        let mut config = config();
        config.password = None;
        assert!(validate(&config).is_err());
    }

    #[test]
    fn a_bad_public_key_is_refused() {
        let mut config = config();
        config.public_key = "not a key".into();
        assert!(validate(&config).is_err());
    }

    #[test]
    fn an_existing_user_skips_sysadminctl() {
        let mut config = config();
        config.create_user = false;
        config.password = None;
        let script = script(&config).unwrap();
        assert!(!script.contains("sysadminctl"));
    }

    #[test]
    fn values_with_quotes_are_shell_quoted() {
        let mut config = config();
        config.guest_user = "it's".into();
        config.password = Some("p'ass".into());
        let script = script(&config).unwrap();
        assert!(script.contains("GUEST='it'\\''s'"));
        assert!(script.contains("'p'\\''ass'"));
    }
}
