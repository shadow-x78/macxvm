// MacXVM - guest Xcode/Simulator probe (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use crate::ssh::SshTarget;
use crate::GuestError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XcodeStatus {
    pub present: bool,
    pub version: String,
    pub simulators: usize,
}

pub fn status(target: &SshTarget) -> Result<XcodeStatus, GuestError> {
    let version = target.run_command(
        "if command -v xcodebuild >/dev/null 2>&1; then xcodebuild -version 2>/dev/null; fi",
    )?;
    if version.trim().is_empty() {
        return Ok(XcodeStatus {
            present: false,
            version: String::new(),
            simulators: 0,
        });
    }
    let listed = target
        .run_command("xcrun simctl list devices available 2>/dev/null | grep -c '^    ' || true")?;
    Ok(XcodeStatus {
        present: true,
        version: version.lines().next().unwrap_or("Xcode").trim().to_string(),
        simulators: listed.trim().parse().unwrap_or(0),
    })
}
