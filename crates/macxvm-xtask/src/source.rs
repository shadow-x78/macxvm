// MacXVM - release source archive (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::path::PathBuf;
use std::process::Command;

use anyhow::{bail, Context, Result};

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn run(out: Option<PathBuf>) -> Result<()> {
    let root = crate::repo_root()?;
    let out =
        out.unwrap_or_else(|| root.join(format!("target/package/macxvm-{VERSION}-source.tar.gz")));
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let status = Command::new("git")
        .args(["archive", "--format=tar.gz", "--prefix"])
        .arg(format!("macxvm-{VERSION}/"))
        .arg("--output")
        .arg(&out)
        .arg("HEAD")
        .current_dir(&root)
        .status()
        .context("run git archive")?;
    if !status.success() {
        bail!("git archive failed");
    }
    if !out.is_file() {
        bail!("git archive produced no file");
    }
    println!("{}", out.display());
    Ok(())
}
