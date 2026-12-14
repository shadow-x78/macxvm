// MacXVM - guest application discovery (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use base64::Engine;
use serde::{Deserialize, Serialize};

use crate::shell::quote;
use crate::ssh::SshTarget;
use crate::GuestError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppEntry {
    pub path: String,
    pub name: String,
    pub bundle_id: String,
    #[serde(default)]
    pub built_in: bool,
    #[serde(default)]
    pub version: String,
}

pub fn name_from_path(path: &str) -> String {
    path.rsplit('/')
        .next()
        .unwrap_or(path)
        .trim_end_matches(".app")
        .to_string()
}

pub fn list_script() -> &'static str {
    "mdfind \"kMDItemContentType == 'com.apple.application-bundle'\" 2>/dev/null | while IFS= read -r p; do id=$(mdls -raw -name kMDItemCFBundleIdentifier \"$p\" 2>/dev/null); ver=$(mdls -raw -name kMDItemVersion \"$p\" 2>/dev/null); case \"$ver\" in ''|'(null)') ver='' ;; esac; case \"$id\" in ''|'(null)') ;; *) printf '%s\\t%s\\t%s\\n' \"$id\" \"$p\" \"$ver\" ;; esac; done"
}

pub fn parse_tsv(output: &str) -> Vec<AppEntry> {
    let mut apps = Vec::new();
    for line in output.lines() {
        let mut fields = line.splitn(3, '\t');
        let Some(bundle) = fields.next().map(str::trim) else {
            continue;
        };
        let Some(path) = fields.next().map(str::trim) else {
            continue;
        };
        let version = fields.next().unwrap_or("").trim().to_string();
        if bundle.is_empty()
            || bundle == "(null)"
            || bundle == "null"
            || path.is_empty()
            || !path.starts_with('/')
        {
            continue;
        }
        apps.push(AppEntry {
            bundle_id: bundle.to_string(),
            name: name_from_path(path),
            path: path.to_string(),
            built_in: path.starts_with("/System/Applications"),
            version,
        });
    }
    apps.sort_by(|a, b| a.name.cmp(&b.name));
    let mut seen = std::collections::HashSet::new();
    apps.retain(|app| seen.insert(app.bundle_id.clone()));
    apps
}

pub fn list(target: &SshTarget) -> Result<Vec<AppEntry>, GuestError> {
    Ok(parse_tsv(&target.run_command(list_script())?))
}

pub fn icon_script(path: &str) -> String {
    let app = quote(path);
    format!(
        r#"set -eu
APP={app}
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
ICON="$APP/Contents/Resources/AppIcon.icns"
if [ -f "$ICON" ]; then
  sips -s format png "$ICON" --out "$TMP/icon.png" >/dev/null 2>&1 || true
fi
if [ ! -f "$TMP/icon.png" ]; then
  qlmanage -t -s 256 -o "$TMP" "$APP" >/dev/null 2>&1 || true
  NAME=$(basename "$APP")
  [ -f "$TMP/$NAME.png" ] && cp "$TMP/$NAME.png" "$TMP/icon.png"
fi
if [ -f "$TMP/icon.png" ]; then
  base64 < "$TMP/icon.png"
else
  echo NO_ICON
fi"#
    )
}

pub fn fetch_icon(
    target: &SshTarget,
    app_path: &str,
    dest: &std::path::Path,
) -> Result<bool, GuestError> {
    let encoded = target.run_command(&icon_script(app_path))?;
    let encoded = encoded.trim();
    if encoded.is_empty() || encoded == "NO_ICON" {
        return Ok(false);
    }
    if encoded.len() > 8 * 1024 * 1024 {
        return Err(GuestError::Apps("icon is larger than 8 MiB".into()));
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|e| GuestError::Apps(format!("icon base64: {e}")))?;
    if bytes.len() > 4 * 1024 * 1024 {
        return Err(GuestError::Apps("icon is larger than 4 MiB".into()));
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(dest, bytes)?;
    Ok(true)
}

pub fn desktop_entry(app: &AppEntry, icon: Option<&std::path::Path>, exec: &str) -> String {
    let icon = icon
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "application-x-executable".into());
    format!(
        "[Desktop Entry]\nType=Application\nName={}\nComment=macOS app {}\nExec={}\nIcon={}\nTerminal=false\nCategories=MacXVM;\n",
        app.name.replace('\n', " "),
        app.bundle_id,
        exec,
        icon
    )
}

pub fn launch(target: &SshTarget, bundle_id: &str) -> Result<(), GuestError> {
    target.run_command(&crate::shell::launch_app(bundle_id))?;
    Ok(())
}

pub fn installer_running(target: &SshTarget) -> Result<bool, GuestError> {
    let output = target.run_command(
        "if pgrep -f 'Setup Assistant' >/dev/null 2>&1; then echo yes; else echo no; fi",
    )?;
    Ok(output.trim() == "yes")
}

pub fn list_windows(
    target: &SshTarget,
) -> Result<Vec<macxvm_window::WindowDescriptor>, GuestError> {
    let command = "osascript -l JavaScript \"$HOME/Library/Application Support/MacXVM/windows.js\"";
    let output = target.run_command(command)?;
    let json = crate::jxa::extract_json(&output)
        .ok_or_else(|| GuestError::WindowList("the reporter printed no JSON array".into()))?;
    crate::app_windows(json)
}

const APP_CACHE_SCHEMA: &str = "macxvm-apps-v1";

fn now_epoch() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AppCache {
    pub schema: String,
    pub updated_at: u64,
    pub apps: Vec<AppEntry>,
}

impl AppCache {
    pub fn new(apps: Vec<AppEntry>) -> Self {
        Self {
            schema: APP_CACHE_SCHEMA.into(),
            updated_at: now_epoch(),
            apps,
        }
    }

    pub fn load(path: &std::path::Path) -> Option<Self> {
        let raw = std::fs::read(path).ok()?;
        let cache: Self = serde_json::from_slice(&raw).ok()?;
        (cache.schema == APP_CACHE_SCHEMA).then_some(cache)
    }

    pub fn save(&self, path: &std::path::Path) -> Result<(), GuestError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(
            &tmp,
            serde_json::to_vec_pretty(self).map_err(|e| GuestError::Apps(e.to_string()))?,
        )?;
        std::fs::rename(tmp, path)?;
        Ok(())
    }

    pub fn age_secs(&self) -> u64 {
        now_epoch().saturating_sub(self.updated_at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_come_from_the_bundle_name() {
        assert_eq!(name_from_path("/Applications/Safari.app"), "Safari");
        assert_eq!(name_from_path("/Applications/Xcode.app"), "Xcode");
    }

    #[test]
    fn the_icon_script_uses_sips_and_qlmanage() {
        let script = icon_script("/Applications/Safari.app");
        assert!(script.contains("sips -s format png"));
        assert!(script.contains("qlmanage -t"));
        assert!(script.contains("base64"));
        assert!(script.contains("/Applications/Safari.app"));
    }

    #[test]
    fn a_desktop_entry_has_the_launch_command_and_icon() {
        let app = AppEntry {
            bundle_id: "com.apple.Safari".into(),
            name: "Safari".into(),
            path: "/Applications/Safari.app".into(),
            built_in: false,
            version: "17.4".into(),
        };
        let entry = desktop_entry(
            &app,
            Some(std::path::Path::new(
                "/home/u/.local/share/macxvm/icons/com.apple.Safari.png",
            )),
            "macxvm apps --name mac launch com.apple.Safari",
        );
        assert!(entry.starts_with("[Desktop Entry]\n"));
        assert!(entry.contains("Name=Safari\n"));
        assert!(entry.contains("Exec=macxvm apps --name mac launch com.apple.Safari\n"));
        assert!(entry.contains("Icon=/home/u/.local/share/macxvm/icons/com.apple.Safari.png\n"));
        assert!(entry.contains("Categories=MacXVM;\n"));
    }

    #[test]
    fn a_cache_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("apps.json");
        let cache = AppCache::new(vec![AppEntry {
            bundle_id: "com.apple.Safari".into(),
            name: "Safari".into(),
            path: "/Applications/Safari.app".into(),
            built_in: false,
            version: "17.4".into(),
        }]);
        cache.save(&path).unwrap();
        let loaded = AppCache::load(&path).unwrap();
        assert_eq!(loaded.apps, cache.apps);
        assert_eq!(loaded.schema, "macxvm-apps-v1");
    }

    #[test]
    fn built_in_apps_are_classified_by_path() {
        let apps = parse_tsv(
            "com.apple.Safari\t/Applications/Safari.app\t17.4\n\
             com.apple.Mail\t/System/Applications/Mail.app\t15.0\n",
        );
        assert_eq!(apps[0].name, "Mail");
        assert!(apps[0].built_in);
        assert_eq!(apps[1].name, "Safari");
        assert_eq!(apps[1].version, "17.4");
        assert!(!apps[1].built_in);
    }

    #[test]
    fn the_tsv_output_is_sorted_and_unique() {
        let apps = parse_tsv(
            "com.apple.Safari\t/Applications/Safari.app\n\
             com.apple.Safari\t/Applications/Safari.app\n\
             com.apple.Safari\t/Applications/Safari Beta.app\n\
             (null)\t/Applications/NoId.app\n\
             com.apple.Mail\t/System/Applications/Mail.app\n",
        );
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0].name, "Mail");
        assert_eq!(apps[1].name, "Safari");
    }

    #[test]
    fn the_list_script_uses_one_ssh_round_trip() {
        let script = list_script();
        assert!(script.contains("mdfind"));
        assert!(script.contains("mdls"));
        assert!(script.contains("printf"));
    }
}
