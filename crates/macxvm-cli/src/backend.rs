// MacXVM - backend command implementations (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::path::PathBuf;

use anyhow::{Context, Result};
use macxvm_backend::{ops, BuildOptions, Paths, Pins, MANIFEST_NAME};

pub fn build(
    force: bool,
    assume_yes: bool,
    source: Option<PathBuf>,
    skip_qemu: bool,
    dry_run: bool,
) -> Result<()> {
    let paths = Paths::discover().context("cannot find the per-user state root")?;
    let pins = Pins::embedded()?;
    let options = BuildOptions {
        force,
        assume_yes,
        skip_qemu,
        source_dir: source,
    };
    let summary = ops::build(&paths, &pins, &options, dry_run)?;
    if dry_run {
        println!("backend build plan ({} steps):", summary.len());
        for step in summary {
            println!("  {step}");
        }
        println!("nothing was executed (--dry-run)");
        return Ok(());
    }
    println!(
        "backend built at {}",
        paths.backend_dir(&pins.short_revision()).display()
    );
    println!(
        "manifest: {}",
        paths
            .backend_dir(&pins.short_revision())
            .join(MANIFEST_NAME)
            .display()
    );
    Ok(())
}

pub fn verify(backend_override: Option<&std::path::Path>) -> Result<bool> {
    let paths = Paths::discover().context("cannot find the per-user state root")?;
    let backend = match backend_override {
        Some(path) => macxvm_backend::Backend::at(path.to_path_buf()),
        None => macxvm_backend::Backend::current(&paths)?,
    };
    let report = ops::verify_with(&paths, backend)?;
    println!(
        "backend: {} ({})",
        report.backend.display(),
        report.revision
    );
    for check in &report.checks {
        println!(
            "  [{}] {:<22} {}",
            if check.ok { "ok" } else { "fail" },
            check.id,
            check.detail
        );
    }
    Ok(report.ok())
}

pub fn notices() -> Result<String> {
    let pins = Pins::embedded()?;
    Ok(ops::notices(&pins))
}
