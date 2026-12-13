// MacXVM - JXA window reporter (Apache-2.0)
// Adapted from WSM's Apache-2.0 guest reporter with attribution.
// https://github.com/mxhm11cr/WSM

pub const WINDOW_LIST_SCRIPT: &str = r#"
ObjC.import('Cocoa');
function run() {
  const options = $.kCGWindowListOptionOnScreenOnly | $.kCGWindowListExcludeDesktopElements;
  const list = $.CGWindowListCopyWindowInfo(options, $.kCGNullWindowID);
  const windows = ObjC.unwrap(list) || [];
  const out = [];
  for (let i = 0; i < windows.length; i++) {
    const w = ObjC.unwrap(windows[i]) || {};
    const bounds = ObjC.unwrap(w.$kCGWindowBounds) || {};
    const pid = Number(ObjC.unwrap(w.$kCGWindowOwnerPID)) || 0;
    let bundleId = '';
    if (pid > 0) {
      const app = $.NSRunningApplication.runningApplicationWithProcessIdentifier(pid);
      if (app) bundleId = String(ObjC.unwrap(app.bundleIdentifier) || '');
    }
    out.push({
      id: Number(ObjC.unwrap(w.$kCGWindowNumber)) || 0,
      pid: pid,
      layer: Number(ObjC.unwrap(w.$kCGWindowLayer)) || 0,
      owner: String(ObjC.unwrap(w.$kCGWindowOwnerName) || ''),
      bundleId: bundleId,
      name: String(ObjC.unwrap(w.$kCGWindowName) || ''),
      alpha: Number(ObjC.unwrap(w.$kCGWindowAlpha)) || 0,
      bounds: {
        X: Number(ObjC.unwrap(bounds.X)) || 0,
        Y: Number(ObjC.unwrap(bounds.Y)) || 0,
        Width: Number(ObjC.unwrap(bounds.Width)) || 0,
        Height: Number(ObjC.unwrap(bounds.Height)) || 0
      }
    });
  }
  return JSON.stringify(out);
}
JSON.stringify(run());
"#;

pub fn extract_json(output: &str) -> Option<&str> {
    output
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| line.starts_with('[') && line.ends_with(']'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_banner_before_the_array_is_ignored() {
        let output = "Last login: now\n[{\"id\":1}]\n";
        assert_eq!(extract_json(output), Some("[{\"id\":1}]"));
    }

    #[test]
    fn a_truncated_array_is_not_accepted() {
        assert!(extract_json("[{\"id\":1}").is_none());
    }

    #[test]
    fn the_script_mentions_the_window_keys() {
        assert!(WINDOW_LIST_SCRIPT.contains("CGWindowListCopyWindowInfo"));
        assert!(WINDOW_LIST_SCRIPT.contains("kCGWindowNumber"));
    }
}
