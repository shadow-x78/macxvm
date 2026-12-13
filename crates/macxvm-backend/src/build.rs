// MacXVM - pinned backend build plan (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::manifest::Manifest;
use crate::patches;
use crate::paths::Paths;
use crate::pins::Pins;
use crate::BackendError;

#[derive(Debug, Clone, Default)]
pub struct BuildOptions {
    pub force: bool,
    pub assume_yes: bool,
    pub skip_qemu: bool,

    pub source_dir: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub enum Step {
    Clone {
        name: &'static str,
        repo: String,
        commit: String,
        dir: PathBuf,
    },
    Apply {
        repo: PathBuf,
        patch: &'static str,
        content: &'static str,
    },
    VerifyCommit {
        repo: PathBuf,
        expected: String,
    },
    Command {
        label: String,
        program: String,
        args: Vec<String>,
        cwd: PathBuf,
        env: Vec<(String, String)>,
    },
    CopyFile {
        from: PathBuf,
        to: PathBuf,
        optional: bool,
    },
    CopyTree {
        from: PathBuf,
        to: PathBuf,
    },
    WriteFile {
        path: PathBuf,
        bytes: Vec<u8>,
    },
}

#[derive(Debug, Clone)]
pub struct BuildPlan {
    pub root: PathBuf,
    pub current: PathBuf,
    pub steps: Vec<Step>,
    pub commands: Vec<String>,
    pub force: bool,
}

impl BuildPlan {
    pub fn summary(&self) -> Vec<String> {
        self.steps.iter().map(Step::label).collect()
    }

    pub fn execute(&self, pins: &Pins) -> Result<PathBuf, BackendError> {
        if self.force && self.root.exists() {
            fs::remove_dir_all(&self.root).map_err(|e| BackendError::Io {
                path: self.root.clone(),
                source: e,
            })?;
        }
        fs::create_dir_all(&self.root).map_err(|e| BackendError::Io {
            path: self.root.clone(),
            source: e,
        })?;
        for step in &self.steps {
            step.run(&self.root)?;
        }
        let manifest = Manifest::for_pins(pins, self.commands.clone())?;
        manifest.write(&self.root)?;
        publish_current(&self.root, &self.current)?;
        Ok(self.root.join(crate::manifest::MANIFEST_NAME))
    }
}

impl Step {
    fn label(&self) -> String {
        match self {
            Step::Clone { name, .. } => format!("clone {name}"),
            Step::Apply { patch, .. } => format!("apply {patch}"),
            Step::VerifyCommit { repo, .. } => format!("verify commit {}", repo.display()),
            Step::Command { label, .. } => label.clone(),
            Step::CopyFile { from, .. } => format!("copy {}", from.display()),
            Step::CopyTree { from, .. } => format!("copy tree {}", from.display()),
            Step::WriteFile { path, .. } => format!("write {}", path.display()),
        }
    }

    fn run(&self, root: &Path) -> Result<(), BackendError> {
        match self {
            Step::Clone {
                repo,
                commit,
                dir,
                name: _,
            } => clone_at(repo, commit, dir),
            Step::Apply {
                repo,
                patch,
                content,
            } => apply_patch(root, repo, patch, content),
            Step::VerifyCommit { repo, expected } => {
                let head = git_output(repo, &["rev-parse", "HEAD"])?;
                if head.trim() != expected {
                    return Err(BackendError::Pins(format!(
                        "{} is at {}, expected {}",
                        repo.display(),
                        head.trim(),
                        expected
                    )));
                }
                Ok(())
            }
            Step::Command {
                label,
                program,
                args,
                cwd,
                env,
            } => run_command(label, program, args, cwd, env),
            Step::CopyFile { from, to, optional } => {
                if !from.exists() && *optional {
                    return Ok(());
                }
                if let Some(parent) = to.parent() {
                    fs::create_dir_all(parent).map_err(|e| BackendError::Io {
                        path: parent.to_path_buf(),
                        source: e,
                    })?;
                }
                fs::copy(from, to).map_err(|e| BackendError::Io {
                    path: from.clone(),
                    source: e,
                })?;
                Ok(())
            }
            Step::CopyTree { from, to } => copy_tree(from, to),
            Step::WriteFile { path, bytes } => {
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).map_err(|e| BackendError::Io {
                        path: parent.to_path_buf(),
                        source: e,
                    })?;
                }
                fs::write(path, bytes).map_err(|e| BackendError::Io {
                    path: path.clone(),
                    source: e,
                })?;
                Ok(())
            }
        }
    }
}

pub fn plan(paths: &Paths, pins: &Pins, options: &BuildOptions) -> Result<BuildPlan, BackendError> {
    let root = paths.backend_dir(&pins.short_revision());
    let src = paths.build_sources();
    let reims = src.join("reims-vgpu");
    let metal = src.join("metal2vulkan-wsm");
    let staging = paths.staging();
    let mut steps = Vec::new();
    let mut commands = Vec::new();

    match &options.source_dir {
        Some(source) => steps.push(Step::CopyTree {
            from: source.clone(),
            to: reims.clone(),
        }),
        None => steps.push(Step::Clone {
            name: "reims-vgpu",
            repo: pins.reims_vgpu.repo.clone(),
            commit: pins.reims_vgpu.commit.clone(),
            dir: reims.clone(),
        }),
    }
    steps.push(Step::Clone {
        name: "metal2vulkan",
        repo: pins.metal2vulkan.repo.clone(),
        commit: pins.metal2vulkan.commit.clone(),
        dir: metal.clone(),
    });

    for (pin, repo) in [(&pins.metal2vulkan, &metal), (&pins.reims_vgpu, &reims)] {
        for patch in &pin.patches {
            let embedded = patches::get(patch)
                .ok_or_else(|| BackendError::Pins(format!("missing embedded patch {patch}")))?;
            steps.push(Step::Apply {
                repo: repo.clone(),
                patch: embedded.path,
                content: embedded.content,
            });
        }
    }

    if !options.skip_qemu {
        steps.push(Step::Command {
            label: "fetch vendor/qemu".into(),
            program: "git".into(),
            args: vec![
                "submodule".into(),
                "update".into(),
                "--init".into(),
                "--depth".into(),
                "1".into(),
                "vendor/qemu".into(),
            ],
            cwd: reims.clone(),
            env: Vec::new(),
        });
        steps.push(Step::VerifyCommit {
            repo: reims.join("vendor/qemu"),
            expected: pins.qemu.commit.clone(),
        });
        for patch in &pins.qemu.patches {
            let embedded = patches::get(patch)
                .ok_or_else(|| BackendError::Pins(format!("missing embedded patch {patch}")))?;
            steps.push(Step::Apply {
                repo: reims.join("vendor/qemu"),
                patch: embedded.path,
                content: embedded.content,
            });
        }
    }

    let mut install_args = vec!["scripts/install-ctl.sh".to_string()];
    if options.assume_yes {
        install_args.push("--yes".into());
    }
    if options.skip_qemu {
        install_args.push("--skip-qemu".into());
    }
    let install_env = vec![
        (
            "XDG_DATA_HOME".into(),
            staging.join("data").display().to_string(),
        ),
        (
            "XDG_CACHE_HOME".into(),
            staging.join("cache").display().to_string(),
        ),
        (
            "CARGO_INSTALL_ROOT".into(),
            staging.join("install").display().to_string(),
        ),
        (
            "CARGO_TARGET_DIR".into(),
            staging.join("target").display().to_string(),
        ),
        ("REIMS_INSTALL_SKIP_HOST_CHECKS".into(), "1".into()),
    ];
    steps.push(Step::Command {
        label: "build reims-vgpu, QEMU and reims-ctl".into(),
        program: "bash".into(),
        args: install_args,
        cwd: reims.clone(),
        env: install_env,
    });
    commands.push("bash scripts/install-ctl.sh --yes".into());
    commands.push("git submodule update --init --depth 1 vendor/qemu".into());
    commands.push("cargo xtask dist --platform vulkan".into());
    commands.push("ninja -C <qemu-build> install".into());

    let install_bin = staging.join("install/bin");
    for (binary, optional) in [
        ("reims-ctl", false),
        ("reims-restore", true),
        ("reims-util", true),
    ] {
        steps.push(Step::CopyFile {
            from: install_bin.join(binary),
            to: root.join("bin").join(binary),
            optional,
        });
    }
    if !options.skip_qemu {
        steps.push(Step::CopyTree {
            from: staging.join("data/reims-ctl/qemu/current"),
            to: root.join("qemu"),
        });
        steps.push(Step::Command {
            label: "brand the QEMU executable".into(),
            program: "ln".into(),
            args: vec!["-sfn".into(), "qemu-system-x86_64".into(), "MacXVM".into()],
            cwd: root.join("qemu/bin"),
            env: Vec::new(),
        });
    }
    steps.push(Step::WriteFile {
        path: root.join("share/macxvm.png"),
        bytes: crate::reims::WINDOW_ICON_PNG.to_vec(),
    });

    Ok(BuildPlan {
        root,
        current: paths.backend_current(),
        steps,
        commands,
        force: options.force,
    })
}

pub fn publish_current(root: &Path, current: &Path) -> Result<(), BackendError> {
    if let Some(parent) = current.parent() {
        fs::create_dir_all(parent).map_err(|e| BackendError::Io {
            path: parent.to_path_buf(),
            source: e,
        })?;
    }
    match fs::symlink_metadata(current) {
        Ok(meta) if meta.is_dir() => {
            fs::remove_dir_all(current).map_err(|e| BackendError::Io {
                path: current.to_path_buf(),
                source: e,
            })?;
        }
        Ok(_) => {
            fs::remove_file(current).map_err(|e| BackendError::Io {
                path: current.to_path_buf(),
                source: e,
            })?;
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            return Err(BackendError::Io {
                path: current.to_path_buf(),
                source: e,
            })
        }
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(root, current).map_err(|e| BackendError::Io {
        path: current.to_path_buf(),
        source: e,
    })?;
    Ok(())
}

fn clone_at(repo: &str, commit: &str, dir: &Path) -> Result<(), BackendError> {
    if dir.join(".git").exists() {
        let head = git_output(dir, &["rev-parse", "HEAD"])?;
        if head.trim() == commit {
            return Ok(());
        }
        fs::remove_dir_all(dir).map_err(|e| BackendError::Io {
            path: dir.to_path_buf(),
            source: e,
        })?;
    }
    if let Some(parent) = dir.parent() {
        fs::create_dir_all(parent).map_err(|e| BackendError::Io {
            path: parent.to_path_buf(),
            source: e,
        })?;
    }
    fs::create_dir_all(dir).map_err(|e| BackendError::Io {
        path: dir.to_path_buf(),
        source: e,
    })?;
    git(dir, &["init", "--quiet"])?;
    git(dir, &["remote", "add", "origin", repo])?;
    git(dir, &["fetch", "--quiet", "--depth", "1", "origin", commit])?;
    git(dir, &["checkout", "--quiet", "--detach", "FETCH_HEAD"])?;
    let head = git_output(dir, &["rev-parse", "HEAD"])?;
    if head.trim() != commit {
        return Err(BackendError::Pins(format!(
            "{} fetched {} instead of {}",
            repo,
            head.trim(),
            commit
        )));
    }
    Ok(())
}

fn apply_patch(root: &Path, repo: &Path, name: &str, content: &str) -> Result<(), BackendError> {
    let file = root.join(name);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(|e| BackendError::Io {
            path: parent.to_path_buf(),
            source: e,
        })?;
    }
    fs::write(&file, content).map_err(|e| BackendError::Io {
        path: file.clone(),
        source: e,
    })?;
    let check = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["apply", "--check"])
        .arg(&file)
        .output()
        .map_err(|e| BackendError::Io {
            path: repo.to_path_buf(),
            source: e,
        })?;
    if !check.status.success() {
        return Err(BackendError::Command {
            program: format!("git apply --check {}", file.display()),
            status: check.status.code(),
            stderr: String::from_utf8_lossy(&check.stderr).trim().to_string(),
        });
    }
    let apply = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["apply"])
        .arg(&file)
        .output()
        .map_err(|e| BackendError::Io {
            path: repo.to_path_buf(),
            source: e,
        })?;
    if !apply.status.success() {
        return Err(BackendError::Command {
            program: format!("git apply {}", file.display()),
            status: apply.status.code(),
            stderr: String::from_utf8_lossy(&apply.stderr).trim().to_string(),
        });
    }
    Ok(())
}

fn git(dir: &Path, args: &[&str]) -> Result<(), BackendError> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| BackendError::Io {
            path: dir.to_path_buf(),
            source: e,
        })?;
    if !output.status.success() {
        return Err(BackendError::Command {
            program: format!("git {}", args.join(" ")),
            status: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    Ok(())
}

fn git_output(dir: &Path, args: &[&str]) -> Result<String, BackendError> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| BackendError::Io {
            path: dir.to_path_buf(),
            source: e,
        })?;
    if !output.status.success() {
        return Err(BackendError::Command {
            program: format!("git {}", args.join(" ")),
            status: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    String::from_utf8(output.stdout).map_err(|e| BackendError::Manifest(e.to_string()))
}

fn run_command(
    label: &str,
    program: &str,
    args: &[String],
    cwd: &Path,
    env: &[(String, String)],
) -> Result<(), BackendError> {
    let mut command = Command::new(program);
    command.args(args).current_dir(cwd);
    for (key, value) in env {
        command.env(key, value);
    }
    let output = command.output().map_err(|e| BackendError::Io {
        path: cwd.to_path_buf(),
        source: e,
    })?;
    if !output.status.success() {
        return Err(BackendError::Command {
            program: format!("{label}: {program} {}", args.join(" ")),
            status: output.status.code(),
            stderr: tail(&String::from_utf8_lossy(&output.stderr), 30),
        });
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), BackendError> {
    let meta = fs::metadata(from).map_err(|e| BackendError::Io {
        path: from.to_path_buf(),
        source: e,
    })?;
    if meta.is_dir() {
        fs::create_dir_all(to).map_err(|e| BackendError::Io {
            path: to.to_path_buf(),
            source: e,
        })?;
        for entry in fs::read_dir(from).map_err(|e| BackendError::Io {
            path: from.to_path_buf(),
            source: e,
        })? {
            let entry = entry.map_err(|e| BackendError::Io {
                path: from.to_path_buf(),
                source: e,
            })?;
            copy_tree(&entry.path(), &to.join(entry.file_name()))?;
        }
        return Ok(());
    }
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|e| BackendError::Io {
            path: parent.to_path_buf(),
            source: e,
        })?;
    }
    fs::copy(from, to).map_err(|e| BackendError::Io {
        path: from.to_path_buf(),
        source: e,
    })?;
    Ok(())
}

fn tail(text: &str, lines: usize) -> String {
    let mut out: Vec<&str> = text.lines().rev().take(lines).collect();
    out.reverse();
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_paths() -> Paths {
        Paths::with_roots(
            PathBuf::from("/tmp/macxvm-test"),
            PathBuf::from("/tmp/macxvm-config"),
        )
    }

    #[test]
    fn the_plan_applies_metal_patches_before_reims_patches() {
        let pins = Pins::embedded().unwrap();
        let plan = plan(&test_paths(), &pins, &BuildOptions::default()).unwrap();
        let summary = plan.summary();
        let metal = summary
            .iter()
            .position(|s| s.contains("metal2vulkan-vk-incomplete"))
            .unwrap();
        let reims = summary
            .iter()
            .position(|s| s.contains("reims-vgpu-headless-mode"))
            .unwrap();
        let qemu = summary
            .iter()
            .position(|s| s.contains("qemu-vnc-60hz-refresh"))
            .unwrap();
        assert!(metal < reims, "{summary:?}");
        assert!(reims < qemu, "{summary:?}");
    }

    #[test]
    fn the_plan_verifies_the_qemu_commit_before_patching_it() {
        let pins = Pins::embedded().unwrap();
        let plan = plan(&test_paths(), &pins, &BuildOptions::default()).unwrap();
        let summary = plan.summary();
        let verify = summary
            .iter()
            .position(|s| s.starts_with("verify commit"))
            .unwrap();
        let patch = summary
            .iter()
            .position(|s| s.contains("qemu-display-latency"))
            .unwrap();
        assert!(verify < patch, "{summary:?}");
    }

    #[test]
    fn planning_with_force_does_not_delete_the_backend() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("data/backend/rev");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("keep"), b"x").unwrap();
        let paths = Paths::with_roots(dir.path().join("data"), dir.path().join("config"));
        let pins = Pins::embedded().unwrap();
        let options = BuildOptions {
            force: true,
            ..BuildOptions::default()
        };
        plan(&paths, &pins, &options).unwrap();
        assert!(
            root.join("keep").is_file(),
            "plan must not delete on --dry-run"
        );
    }

    #[test]
    fn publishing_current_replaces_a_previous_link() {
        let dir = tempfile::tempdir().unwrap();
        let current = dir.path().join("backend/current");
        std::fs::create_dir_all(dir.path().join("backend/old")).unwrap();
        publish_current(&dir.path().join("backend/old"), &current).unwrap();
        publish_current(&dir.path().join("backend/new"), &current).unwrap();
        let target = std::fs::read_link(&current).unwrap();
        assert!(target.ends_with("backend/new"));
    }

    #[test]
    fn skip_qemu_keeps_the_qemu_steps_out() {
        let pins = Pins::embedded().unwrap();
        let options = BuildOptions {
            skip_qemu: true,
            ..BuildOptions::default()
        };
        let plan = plan(&test_paths(), &pins, &options).unwrap();
        assert!(!plan.summary().iter().any(|s| s.contains("vendor/qemu")));
    }
}
