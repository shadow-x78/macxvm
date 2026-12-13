// MacXVM - backend operations shared by the CLI and xtask (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::build::{self, BuildOptions};
use crate::manifest::Manifest;
use crate::paths::Paths;
use crate::pins::Pins;
use crate::reims::ReimsCtl;
use crate::{Backend, BackendError};

#[derive(Debug, Clone)]
pub struct VerifyCheck {
    pub id: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct VerifyReport {
    pub backend: PathBuf,
    pub revision: String,
    pub checks: Vec<VerifyCheck>,
}

impl VerifyReport {
    pub fn ok(&self) -> bool {
        self.checks.iter().all(|c| c.ok)
    }
}

pub fn build(
    paths: &Paths,
    pins: &Pins,
    options: &BuildOptions,
    dry_run: bool,
) -> Result<Vec<String>, BackendError> {
    crate::patches::verify_lock().map_err(BackendError::Pins)?;
    let plan = build::plan(paths, pins, options)?;
    let summary = plan.summary();
    if !dry_run {
        plan.execute(pins)?;
    }
    Ok(summary)
}

pub fn verify(paths: &Paths) -> Result<VerifyReport, BackendError> {
    verify_with(paths, Backend::current(paths)?)
}

pub fn verify_with(paths: &Paths, backend: Backend) -> Result<VerifyReport, BackendError> {
    let manifest = backend.manifest()?;
    manifest.verify()?;
    let pins = Pins::embedded()?;
    manifest.assert_pinned(&pins)?;
    let mut checks = vec![VerifyCheck {
        id: "manifest".into(),
        ok: true,
        detail: format!("{} pinned components", manifest.components.len()),
    }];

    let ctl = ReimsCtl::in_backend(&backend.root).or_else(|| ReimsCtl::discover(paths).ok());
    match ctl {
        Some(ctl) => {
            match ctl.doctor() {
                Ok(out) => checks.push(VerifyCheck {
                    id: "reims-ctl-doctor".into(),
                    ok: true,
                    detail: first_line(&out),
                }),
                Err(e) => checks.push(VerifyCheck {
                    id: "reims-ctl-doctor".into(),
                    ok: false,
                    detail: e.to_string(),
                }),
            }
            match ctl.gpus() {
                Ok(out) => checks.push(VerifyCheck {
                    id: "reims-ctl-gpus".into(),
                    ok: !out.trim().is_empty(),
                    detail: first_line(&out),
                }),
                Err(e) => checks.push(VerifyCheck {
                    id: "reims-ctl-gpus".into(),
                    ok: false,
                    detail: e.to_string(),
                }),
            }
        }
        None => checks.push(VerifyCheck {
            id: "reims-ctl".into(),
            ok: false,
            detail: "no bin/reims-ctl in the backend or on PATH".into(),
        }),
    }

    let qemu = backend.qemu();
    if qemu.is_file() {
        match Command::new(&qemu).args(["-device", "help"]).output() {
            Ok(out) => {
                let help = String::from_utf8_lossy(&out.stdout);
                checks.push(VerifyCheck {
                    id: "qemu-reims-graphics".into(),
                    ok: out.status.success() && help.contains("reims-graphics-pci"),
                    detail: if help.contains("reims-graphics-pci") {
                        "reims-graphics-pci present".into()
                    } else {
                        "QEMU has no reims-graphics-pci".into()
                    },
                });
            }
            Err(e) => checks.push(VerifyCheck {
                id: "qemu-reims-graphics".into(),
                ok: false,
                detail: e.to_string(),
            }),
        }
    } else {
        checks.push(VerifyCheck {
            id: "qemu-binary".into(),
            ok: false,
            detail: format!("{} is missing", qemu.display()),
        });
    }

    match Command::new("vulkaninfo").arg("--summary").output() {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            let api = parse_vulkan_api(&text).map(|(_, _, raw)| raw);
            checks.push(VerifyCheck {
                id: "vulkan".into(),
                ok: out.status.success() && api.is_some(),
                detail: api.unwrap_or_else(|| "no apiVersion in vulkaninfo".into()),
            });
        }
        Err(e) => checks.push(VerifyCheck {
            id: "vulkan".into(),
            ok: false,
            detail: e.to_string(),
        }),
    }

    Ok(VerifyReport {
        backend: backend.root,
        revision: manifest.revision,
        checks,
    })
}

pub fn adopt(paths: &Paths, tree: &Path, pins: &Pins) -> Result<(), BackendError> {
    Manifest::for_pins(pins, vec!["local build".into()])?.write(tree)?;
    build::publish_current(tree, &paths.backend_current())
}

pub fn notices(pins: &Pins) -> String {
    let mut out = String::from(
        "MacXVM backend licenses and obligations\n\n\
         Host application: Apache-2.0. The backend is built from pinned source at setup.\n\
         A release that distributes a backend binary must also distribute its corresponding\n\
         source and the GPL/LGPL texts.\n\n",
    );
    for (name, pin) in pins.build_components() {
        out.push_str(&format!(
            "{name}: {} at {}\n  {}\n",
            pin.repo, pin.commit, pin.license
        ));
        for patch in &pin.patches {
            out.push_str(&format!("  patch: {patch}\n"));
        }
    }
    out
}

pub fn parse_vulkan_api(text: &str) -> Option<(u32, u32, String)> {
    for line in text.lines() {
        let Some(rest) = line.split("apiVersion").nth(1) else {
            continue;
        };
        let value = rest.trim().trim_start_matches('=').trim();
        let mut parts = value.split('.');
        let major = parts.next().and_then(|p| p.parse().ok())?;
        let minor = parts.next().and_then(|p| p.parse().ok())?;
        let raw = value.split_whitespace().next().unwrap_or(value).to_string();
        return Some((major, minor, raw));
    }
    None
}

pub fn first_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notices_name_every_build_component_and_license() {
        let pins = Pins::embedded().unwrap();
        let text = notices(&pins);
        assert!(text.contains("reims-vgpu"));
        assert!(text.contains("GPL-2.0"));
        assert!(text.contains("Apache-2.0"));
    }

    #[test]
    fn vulkan_api_is_extracted() {
        assert_eq!(
            parse_vulkan_api("apiVersion = 1.4.318\n"),
            Some((1, 4, "1.4.318".into()))
        );
        assert_eq!(parse_vulkan_api("nothing"), None);
    }
}
