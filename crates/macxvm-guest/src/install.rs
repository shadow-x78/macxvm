// MacXVM - guest installer transport (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::path::Path;

use crate::shell::quote;
use crate::ssh::SshTarget;
use crate::GuestError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKind {
    Dmg,
    Pkg,
}

impl InstallKind {
    pub fn extension(self) -> &'static str {
        match self {
            InstallKind::Dmg => "dmg",
            InstallKind::Pkg => "pkg",
        }
    }
}

pub fn kind(path: &Path) -> Result<InstallKind, GuestError> {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .as_deref()
    {
        Some("dmg") => Ok(InstallKind::Dmg),
        Some("pkg") => Ok(InstallKind::Pkg),
        _ => Err(GuestError::Install(
            "the installer must be a .dmg or .pkg".into(),
        )),
    }
}

pub const INSTALLED_MARKER: &str = "INSTALLED";

pub fn script(remote: &str, kind: InstallKind) -> String {
    let file = quote(remote);
    match kind {
        InstallKind::Dmg => format!(
            r#"set -eu
FILE={file}
MP=$(mktemp -d)
trap 'hdiutil detach "$MP" >/dev/null 2>&1 || true; rm -rf "$MP"' EXIT
hdiutil attach -nobrowse -readonly -quiet "$FILE" -mountpoint "$MP"
APP=$(find "$MP" -name '*.app' -type d -prune | head -n 1)
[ -n "$APP" ] || {{ echo 'no .app in the disk image' >&2; exit 1; }}
NAME=$(basename "$APP")
sudo rm -rf "/Applications/$NAME"
sudo ditto "$APP" "/Applications/$NAME"
rm -f "$FILE"
echo {marker}"#,
            marker = INSTALLED_MARKER
        ),
        InstallKind::Pkg => format!(
            "set -eu
FILE={file}
sudo installer -pkg \"$FILE\" -target /
rm -f \"$FILE\"
echo {marker}
",
            marker = INSTALLED_MARKER
        ),
    }
}

pub fn install(target: &SshTarget, local: &Path) -> Result<String, GuestError> {
    let kind = kind(local)?;
    let remote = format!(
        "/tmp/macxvm-install-{}.{}",
        std::process::id(),
        kind.extension()
    );
    target.copy_to(local, &remote)?;
    target.run_script(&script(&remote, kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_dmg_and_pkg_are_installers() {
        assert_eq!(kind(Path::new("x.dmg")).unwrap(), InstallKind::Dmg);
        assert_eq!(kind(Path::new("x.PKG")).unwrap(), InstallKind::Pkg);
        assert!(kind(Path::new("x.zip")).is_err());
    }

    #[test]
    fn the_dmg_script_copies_the_app_and_ejects() {
        let script = script("/tmp/x.dmg", InstallKind::Dmg);
        assert!(script.contains("hdiutil attach"));
        assert!(script.contains("ditto"));
        assert!(script.contains("hdiutil detach"));
        assert!(script.contains(INSTALLED_MARKER));
    }

    #[test]
    fn the_pkg_script_uses_installer() {
        let script = script("/tmp/x.pkg", InstallKind::Pkg);
        assert!(script.contains("sudo installer -pkg"));
        assert!(script.contains(INSTALLED_MARKER));
    }
}
