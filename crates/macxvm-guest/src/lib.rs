// MacXVM - macOS guest integration (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use serde::{Deserialize, Serialize};

pub mod apps;
pub mod audio;
pub mod clipboard;
pub mod install;
pub mod jxa;
pub mod metal;
pub mod provision;
pub mod shell;
pub mod ssh;
pub mod xcode;

#[derive(Debug, thiserror::Error)]
pub enum GuestError {
    #[error("guest JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("guest window list: {0}")]
    WindowList(String),
    #[error("guest provisioning: {0}")]
    Provision(String),
    #[error("guest SSH: {0}")]
    Ssh(String),
    #[error("guest I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("guest clipboard: {0}")]
    Clipboard(String),
    #[error("guest app cache: {0}")]
    Apps(String),
    #[error("guest install: {0}")]
    Install(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct WindowBounds {
    #[serde(rename = "X", default)]
    pub x: f64,
    #[serde(rename = "Y", default)]
    pub y: f64,
    #[serde(rename = "Width", default)]
    pub width: f64,
    #[serde(rename = "Height", default)]
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct GuestWindow {
    #[serde(rename = "id")]
    pub id: u64,
    #[serde(rename = "pid")]
    pub pid: i64,
    #[serde(rename = "layer")]
    pub layer: i64,
    #[serde(rename = "owner", default)]
    pub owner: String,
    #[serde(rename = "bundleId", default)]
    pub bundle_id: String,
    #[serde(rename = "name", default)]
    pub name: String,
    #[serde(rename = "alpha", default = "default_alpha")]
    pub alpha: f64,
    #[serde(rename = "bounds")]
    pub bounds: WindowBounds,
}

fn default_alpha() -> f64 {
    1.0
}

impl GuestWindow {
    pub fn is_app_window(&self) -> bool {
        self.pid > 0
            && (0..=25).contains(&self.layer)
            && self.alpha > 0.0
            && self.bounds.width >= 1.0
            && self.bounds.height >= 1.0
            && !self.bundle_id.is_empty()
    }

    pub fn title(&self) -> String {
        if self.name.is_empty() {
            self.owner.clone()
        } else {
            self.name.clone()
        }
    }

    pub fn to_descriptor(&self) -> Option<macxvm_window::WindowDescriptor> {
        if !self.is_app_window() {
            return None;
        }
        Some(macxvm_window::WindowDescriptor {
            id: self.id,
            title: self.title(),
            bounds: macxvm_window::Rect {
                x: self.bounds.x.round() as i32,
                y: self.bounds.y.round() as i32,
                width: self.bounds.width.round().max(1.0) as u32,
                height: self.bounds.height.round().max(1.0) as u32,
            },
            bundle_id: self.bundle_id.clone(),
        })
    }
}

pub(crate) fn parse_windows(json: &str) -> Result<Vec<GuestWindow>, GuestError> {
    let windows: Vec<GuestWindow> = serde_json::from_str(json)?;
    Ok(windows)
}

pub(crate) fn app_windows(json: &str) -> Result<Vec<macxvm_window::WindowDescriptor>, GuestError> {
    let windows = parse_windows(json)?;
    Ok(windows
        .into_iter()
        .filter_map(|w| w.to_descriptor())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"[
      {"id":10,"pid":100,"layer":0,"owner":"Safari","bundleId":"com.apple.Safari","name":"Start Page","alpha":1,"bounds":{"X":10.4,"Y":40.8,"Width":800.2,"Height":600.1}},
      {"id":11,"pid":100,"layer":25,"owner":"Safari","bundleId":"com.apple.Safari","name":"","alpha":1,"bounds":{"X":0,"Y":0,"Width":300,"Height":200}},
      {"id":12,"pid":99,"layer":-1,"owner":"Window Server","bundleId":"com.apple.WindowServer","name":"Desktop","alpha":1,"bounds":{"X":0,"Y":0,"Width":1920,"Height":1080}},
      {"id":13,"pid":101,"layer":0,"owner":"Dock","bundleId":"com.apple.dock","name":"Dock","alpha":0,"bounds":{"X":0,"Y":1000,"Width":1920,"Height":80}}
    ]"#;

    #[test]
    fn only_app_layer_windows_are_mapped() {
        let windows = parse_windows(SAMPLE).unwrap();
        assert_eq!(windows.len(), 4);
        let mapped = app_windows(SAMPLE).unwrap();
        assert_eq!(mapped.len(), 2);
        assert_eq!(mapped[0].bounds.x, 10);
        assert_eq!(mapped[0].bounds.width, 800);
        assert_eq!(mapped[1].title, "Safari");
    }

    #[test]
    fn fractional_bounds_round_to_pixels() {
        let windows = parse_windows(SAMPLE).unwrap();
        let desc = windows[0].to_descriptor().unwrap();
        assert_eq!(desc.bounds.y, 41);
        assert_eq!(desc.bounds.height, 600);
    }

    #[test]
    fn a_zero_size_window_is_not_a_surface() {
        let json = r#"[{"id":1,"pid":2,"layer":0,"owner":"X","bundleId":"x","bounds":{"Width":0,"Height":10}}]"#;
        assert!(app_windows(json).unwrap().is_empty());
    }
}
