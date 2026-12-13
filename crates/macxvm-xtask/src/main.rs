// MacXVM - build/packaging tasks (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use macxvm_backend::{ops, BuildOptions, Paths, Pins};

mod package;
mod source;

#[derive(Debug, Parser)]
#[command(name = "macxvm-xtask", about = "MacXVM repository tasks")]
struct Cli {
    #[command(subcommand)]
    command: Task,
}

#[derive(Debug, Subcommand)]
enum Task {
    Backend {
        #[command(subcommand)]
        command: BackendTask,
    },

    Notices,

    Package {
        #[arg(long, default_value = "all")]
        format: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },

    Source {
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

#[derive(Debug, Subcommand)]
enum BackendTask {
    Build {
        #[arg(long)]
        force: bool,
        #[arg(long)]
        yes: bool,
        #[arg(long)]
        source: Option<PathBuf>,
        #[arg(long)]
        skip_qemu: bool,
        #[arg(long)]
        dry_run: bool,
    },
    Verify,
}

fn repo_root() -> Result<PathBuf> {
    let cwd = std::env::current_dir()?;
    if cwd.join("Cargo.toml").is_file() && cwd.join("patches/SHA256SUMS").is_file() {
        return Ok(cwd);
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    if root.join("patches/SHA256SUMS").is_file() {
        Ok(root)
    } else {
        anyhow::bail!("run this task from the MacXVM repository")
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("macxvm-xtask: {error:#}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<bool> {
    let cli = Cli::parse();
    match cli.command {
        Task::Backend { command } => match command {
            BackendTask::Build {
                force,
                yes,
                source,
                skip_qemu,
                dry_run,
            } => {
                let paths = Paths::discover().context("cannot find the per-user state root")?;
                let pins = Pins::embedded()?;
                let options = BuildOptions {
                    force,
                    assume_yes: yes,
                    skip_qemu,
                    source_dir: source,
                };
                let summary = ops::build(&paths, &pins, &options, dry_run)?;
                if dry_run {
                    for step in summary {
                        println!("{step}");
                    }
                    return Ok(true);
                }
                println!(
                    "backend: {}",
                    paths.backend_dir(&pins.short_revision()).display()
                );
                Ok(true)
            }
            BackendTask::Verify => {
                let paths = Paths::discover().context("cannot find the per-user state root")?;
                let report = ops::verify(&paths)?;
                println!(
                    "backend: {} ({})",
                    report.backend.display(),
                    report.revision
                );
                for check in &report.checks {
                    println!(
                        "[{}] {:<22} {}",
                        if check.ok { "ok" } else { "fail" },
                        check.id,
                        check.detail
                    );
                }
                Ok(report.ok())
            }
        },
        Task::Notices => {
            let pins = Pins::embedded()?;
            print!("{}", ops::notices(&pins));
            Ok(true)
        }
        Task::Package { format, out } => {
            package::run(&format, out)?;
            Ok(true)
        }
        Task::Source { out } => {
            source::run(out)?;
            Ok(true)
        }
    }
}
