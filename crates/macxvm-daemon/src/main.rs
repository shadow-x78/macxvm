// MacXVM - per-VM broker daemon (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use macxvm_backend::{Paths, VmPaths};
use macxvm_daemon::broker::{run, BrokerConfig};
use macxvm_guest::ssh::SshTarget;

#[derive(Debug, Parser)]
#[command(name = "macxvm-daemon", about = "MacXVM per-VM socket broker")]
struct Args {
    #[arg(long)]
    vm: String,
    #[arg(long, default_value = macxvm_backend::DEFAULT_SSH_USER)]
    ssh_user: String,
    #[arg(long)]
    key: Option<PathBuf>,
}

fn main() -> ExitCode {
    match run_daemon() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("macxvm-daemon: {error}");
            ExitCode::from(1)
        }
    }
}

fn run_daemon() -> Result<(), String> {
    let args = Args::parse();
    let paths = Paths::discover().map_err(|e| e.to_string())?;
    let key = args.key.unwrap_or_else(|| paths.ssh_key());
    if !key.is_file() {
        return Err(format!(
            "SSH key {} is missing; run `macxvm ssh-key`",
            key.display()
        ));
    }
    let vm = VmPaths::discover(&args.vm).map_err(|e| e.to_string())?;
    if !vm.is_running() {
        return Err(format!("{} is not running", args.vm));
    }
    let port = vm
        .ssh_port()
        .ok_or_else(|| format!("{} has no SSH forward", args.vm))?;
    run(BrokerConfig {
        vm: args.vm,
        control_socket: vm.daemon_control,
        frames_socket: vm.daemon_frames,
        pidfile: vm.daemon_pid,
        qmp_socket: vm.qmp_socket,
        vnc_socket: vm.vnc_socket,
        ssh: SshTarget::loopback(port, &args.ssh_user, key),
    })
}
