// MacXVM - native Linux client CLI (Apache-2.0)
// https://github.com/shadow-x78/macxvm

mod backend;
mod bench;
mod diagnose;
mod doctor;
mod setup;
mod state;
mod supervisor;

use std::fs::OpenOptions;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{ExitCode, Stdio};

use crate::setup::{SetupEvent, SetupState};
use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use macxvm_backend::{Backend, Paths, ReimsCtl, VmPaths};
use macxvm_daemon::protocol::ControlClient;
use macxvm_guest::provision::{script as provision_script, ProvisionConfig};
use macxvm_guest::ssh::{ensure_keypair, public_path, SshTarget};
use macxvm_qmp::connect_unix;

#[derive(Debug, Parser)]
#[command(
    name = "macxvm",
    version,
    about = "Native Linux client for macOS applications on a reims-vgpu guest",
    arg_required_else_help = true
)]
struct Cli {
    #[arg(long, global = true)]
    backend: Option<PathBuf>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Doctor {
        #[arg(long)]
        json: bool,
    },

    Setup {
        #[arg(long, default_value = macxvm_backend::DEFAULT_VM)]
        name: String,
    },

    Backend {
        #[command(subcommand)]
        command: BackendCommands,
    },

    Create {
        name: String,
        #[arg(long, default_value = "tahoe")]
        macos: String,
        #[arg(long)]
        cpus: Option<u32>,
        #[arg(long)]
        memory: Option<String>,
        #[arg(long)]
        disk_size: Option<String>,

        #[arg(long)]
        ssh_port: Option<u16>,
        #[arg(long)]
        gpu: Option<String>,
        #[arg(long)]
        displays: Option<u32>,
        #[arg(long)]
        resolution: Option<String>,
        #[arg(long, num_args = 0..=1, default_missing_value = "true")]
        audio: Option<bool>,
        #[arg(long, num_args = 0..=1, default_missing_value = "true")]
        network: Option<bool>,
        #[arg(long)]
        mac: Option<String>,
        #[arg(long)]
        start: bool,
        #[arg(long)]
        no_vnc: bool,
    },

    Start {
        name: String,
    },

    Stop {
        name: String,
        #[arg(long)]
        force: bool,
    },

    Status,

    Recover {
        name: String,
        #[arg(long)]
        json: bool,
    },

    Daemon {
        #[command(subcommand)]
        command: DaemonCommands,
    },

    Logs {
        name: String,
        #[arg(long)]
        serial: bool,
        #[arg(long, default_value_t = 80)]
        lines: usize,
    },

    Auto {
        name: String,
        #[arg(long, default_value = macxvm_backend::DEFAULT_SSH_USER)]
        ssh_user: String,
        #[arg(long)]
        guest_user: Option<String>,
        #[arg(long)]
        key: Option<PathBuf>,
        #[arg(long)]
        open: bool,
    },

    Desktop {
        name: String,
        #[arg(long, default_value = macxvm_backend::DEFAULT_SSH_USER)]
        ssh_user: String,
        #[arg(long)]
        key: Option<PathBuf>,
    },

    Provision {
        name: String,
        #[arg(long, default_value = macxvm_backend::DEFAULT_SSH_USER)]
        ssh_user: String,
        #[arg(long)]
        key: Option<PathBuf>,
        #[arg(long)]
        guest_user: Option<String>,
        #[arg(long)]
        password: Option<String>,
        #[arg(long)]
        create_user: bool,
        #[arg(long)]
        auto_login: bool,
    },

    SshKey {
        #[arg(long)]
        path: Option<PathBuf>,
    },

    Pause {
        name: String,
    },

    Resume {
        name: String,
    },

    Apps {
        #[command(subcommand)]
        command: Option<AppsCommands>,
        #[arg(long, default_value = macxvm_backend::DEFAULT_VM)]
        name: String,
        #[arg(long, default_value = macxvm_backend::DEFAULT_SSH_USER)]
        ssh_user: String,
        #[arg(long)]
        key: Option<PathBuf>,
        #[arg(long)]
        refresh: bool,
    },

    Share {
        #[command(subcommand)]
        command: ShareCommands,
    },

    Devices {
        name: String,
    },

    Settings {
        #[command(subcommand)]
        command: SettingsCommands,
    },

    Camera {
        #[command(subcommand)]
        command: CameraCommands,
    },

    Audio {
        #[command(subcommand)]
        command: AudioCommands,
        #[arg(long, default_value = macxvm_backend::DEFAULT_VM)]
        name: String,
        #[arg(long, default_value = macxvm_backend::DEFAULT_SSH_USER)]
        ssh_user: String,
        #[arg(long)]
        key: Option<PathBuf>,
    },

    Clipboard {
        #[command(subcommand)]
        command: ClipboardCommands,
        #[arg(long, default_value = macxvm_backend::DEFAULT_VM)]
        name: String,
        #[arg(long, default_value = macxvm_backend::DEFAULT_SSH_USER)]
        ssh_user: String,
        #[arg(long)]
        key: Option<PathBuf>,
    },

    Usb {
        name: Option<String>,
        #[arg(long = "add")]
        add: Vec<String>,
        #[arg(long = "remove")]
        remove: Vec<String>,
    },

    Idle {
        name: String,
        #[arg(long)]
        pause_after: Option<u64>,
        #[arg(long)]
        stop_after: Option<u64>,
        #[arg(long)]
        interval: Option<u64>,
        #[arg(long, default_value = macxvm_backend::DEFAULT_SSH_USER)]
        ssh_user: String,
        #[arg(long)]
        key: Option<PathBuf>,
    },

    Bench {
        name: String,
        #[arg(long, default_value_t = 10)]
        seconds: u64,
        #[arg(long)]
        json: bool,
    },

    Soak {
        name: String,
        #[arg(long, default_value_t = 240.0)]
        minutes: f64,
        #[arg(long)]
        json: bool,
    },

    Accept {
        name: String,
        #[arg(long, default_value = macxvm_backend::DEFAULT_SSH_USER)]
        ssh_user: String,
        #[arg(long)]
        key: Option<PathBuf>,
        #[arg(long, default_value = "com.apple.Safari")]
        app: String,
        #[arg(long, default_value_t = 0)]
        perf_seconds: u64,
        #[arg(long, default_value_t = 0.0)]
        soak_minutes: f64,
        #[arg(long)]
        json: bool,
    },

    Update {
        #[command(subcommand)]
        command: UpdateCommands,
    },

    Diagnose {
        #[arg(long, default_value = macxvm_backend::DEFAULT_VM)]
        name: String,
        #[arg(long, default_value = macxvm_backend::DEFAULT_SSH_USER)]
        ssh_user: String,
        #[arg(long)]
        key: Option<PathBuf>,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },

    Version,
}

#[derive(Debug, Subcommand)]
enum UpdateCommands {
    Check {
        manifest: PathBuf,
        #[arg(long)]
        public_key: PathBuf,
        #[arg(long)]
        json: bool,
    },
    Apply {
        manifest: PathBuf,
        #[arg(long)]
        public_key: PathBuf,
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Debug, Subcommand)]
enum DaemonCommands {
    Start {
        name: String,
        #[arg(long, default_value = macxvm_backend::DEFAULT_SSH_USER)]
        ssh_user: String,
        #[arg(long)]
        key: Option<PathBuf>,
    },
    Stop {
        name: String,
    },
    Status {
        name: String,
    },
}

#[derive(Debug, Subcommand)]
enum CameraCommands {
    List,
    Attach { name: String, device: String },
    Detach { name: String, device: String },
}

#[derive(Debug, Subcommand)]
enum AudioCommands {
    Status,
    Gui,
}

#[derive(Debug, Subcommand)]
enum ClipboardCommands {
    Get,
    Set { text: String },

    Watch,

    Sync,
}

#[derive(Debug, Subcommand)]
#[allow(clippy::large_enum_variant)]
enum SettingsCommands {
    Show { name: String },
    Set(SettingsSetArgs),
    Gui,
}

#[derive(Debug, Args)]
struct SettingsSetArgs {
    name: String,
    #[arg(long)]
    cpus: Option<u32>,
    #[arg(long)]
    memory: Option<String>,
    #[arg(long)]
    audio: Option<bool>,
    #[arg(long)]
    audio_backend: Option<String>,
    #[arg(long)]
    network: Option<bool>,
    #[arg(long)]
    ssh_port: Option<u16>,
    #[arg(long)]
    gpu: Option<String>,
    #[arg(long)]
    displays: Option<u32>,
    #[arg(long)]
    resolution: Option<String>,
    #[arg(long)]
    disk_controller: Option<String>,
    #[arg(long)]
    mac: Option<String>,
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    borderless: Option<bool>,
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    capture: Option<bool>,
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    logs: Option<bool>,
    #[arg(long)]
    log_level: Option<String>,
    #[arg(long)]
    stop_timeout: Option<u64>,
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    pause_idle: Option<bool>,
    #[arg(long)]
    idle_pause: Option<u64>,
    #[arg(long)]
    idle_stop: Option<u64>,
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    start_at_login: Option<bool>,
    #[arg(long)]
    modifier: Option<String>,
    #[arg(long = "env")]
    env: Vec<String>,
    #[arg(long)]
    extra_args: Option<String>,
}

#[derive(Debug, Subcommand)]
enum ShareCommands {
    Add {
        path: PathBuf,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        readonly: bool,
        #[arg(long)]
        port: Option<u16>,
    },

    Remove {
        name: String,
    },

    Show,

    Serve,

    Mount {
        name: String,
        #[arg(long, default_value = macxvm_backend::DEFAULT_SSH_USER)]
        ssh_user: String,
        #[arg(long)]
        key: Option<PathBuf>,
    },

    Login {
        name: String,
        #[arg(long, default_value = macxvm_backend::DEFAULT_SSH_USER)]
        ssh_user: String,
        #[arg(long)]
        key: Option<PathBuf>,
    },
}

#[derive(Debug, Subcommand)]
enum AppsCommands {
    List,

    Launch { bundle_id: String },

    Windows,

    Open,

    Shortcut { bundle_id: String },

    Install { path: PathBuf },
}

#[derive(Debug, Subcommand)]
enum BackendCommands {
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

    Adopt {
        path: PathBuf,
    },

    Notices,
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("macxvm: {error:#}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<bool> {
    let cli = Cli::parse();
    let backend_override = cli.backend.as_deref();
    match cli.command {
        Commands::Doctor { json } => doctor::run(json, backend_override),
        Commands::Setup { name } => setup(&name),
        Commands::Backend { command } => match command {
            BackendCommands::Build {
                force,
                yes,
                source,
                skip_qemu,
                dry_run,
            } => {
                backend::build(force, yes, source, skip_qemu, dry_run)?;
                Ok(true)
            }
            BackendCommands::Verify => backend::verify(backend_override),
            BackendCommands::Adopt { path } => {
                let pins = macxvm_backend::Pins::embedded()?;
                let paths = Paths::discover()?;
                macxvm_backend::ops::adopt(&paths, &path, &pins)?;
                println!("adopted {}", path.display());
                Ok(true)
            }
            BackendCommands::Notices => {
                print!("{}", backend::notices()?);
                Ok(true)
            }
        },
        Commands::Create {
            name,
            macos,
            cpus,
            memory,
            disk_size,
            ssh_port,
            gpu,
            displays,
            resolution,
            audio,
            network,
            mac,
            start,
            no_vnc,
        } => create_vm(
            backend_override,
            CreateRequest {
                name: &name,
                macos: &macos,
                cpus,
                memory: memory.as_deref(),
                disk_size: disk_size.as_deref(),
                ssh_port,
                gpu: gpu.as_deref(),
                displays,
                resolution: resolution.as_deref(),
                audio,
                network,
                mac: mac.as_deref(),
                start,
                no_vnc,
            },
        ),
        Commands::Start { name } => {
            let ctl = reims_ctl(backend_override)?;
            let vm = VmPaths::discover(&name)?;
            if !vm.is_running() {
                reset_vnc_socket(&vm)?;
            }
            print!("{}", ctl.start(&name)?);
            println!("QMP: {}", vm.qmp_socket.display());
            println!("VNC: {}", vm.vnc_socket.display());
            println!("next: macxvm desktop {name}");
            Ok(true)
        }
        Commands::Stop { name, force } => stop_vm(backend_override, &name, force),
        Commands::Status => {
            let ctl = reims_ctl(backend_override)?;
            print!("{}", ctl.list()?);
            Ok(true)
        }
        Commands::Recover { name, json } => recover_command(&name, json),
        Commands::Daemon { command } => daemon_command(command),
        Commands::Logs {
            name,
            serial,
            lines,
        } => print_logs(&name, serial, lines),
        Commands::Auto {
            name,
            ssh_user,
            guest_user,
            key,
            open,
        } => auto(&name, &ssh_user, guest_user.as_deref(), key, open),
        Commands::Desktop {
            name,
            ssh_user,
            key,
        } => desktop(&name, &ssh_user, key),
        Commands::Provision {
            name,
            ssh_user,
            key,
            guest_user,
            password,
            create_user,
            auto_login,
        } => provision(
            &name,
            &ssh_user,
            key,
            guest_user.as_deref(),
            password,
            create_user,
            auto_login,
        ),
        Commands::SshKey { path } => ssh_key(path),
        Commands::Pause { name } => pause_resume(PauseAction::Pause, &name),
        Commands::Resume { name } => pause_resume(PauseAction::Resume, &name),
        Commands::Apps {
            command,
            name,
            ssh_user,
            key,
            refresh,
        } => apps_command(
            command.unwrap_or(AppsCommands::List),
            &name,
            &ssh_user,
            key,
            refresh,
        ),
        Commands::Share { command } => share_command(command),
        Commands::Devices { name } => devices_command(backend_override, &name),
        Commands::Settings { command } => settings_command(command, backend_override),
        Commands::Camera { command } => camera_command(backend_override, command),
        Commands::Audio {
            command,
            name,
            ssh_user,
            key,
        } => audio_command(command, &name, &ssh_user, key),
        Commands::Clipboard {
            command,
            name,
            ssh_user,
            key,
        } => clipboard_command(command, &name, &ssh_user, key),
        Commands::Usb { name, add, remove } => {
            usb_command(backend_override, name.as_deref(), &add, &remove)
        }
        Commands::Idle {
            name,
            pause_after,
            stop_after,
            interval,
            ssh_user,
            key,
        } => idle(&name, pause_after, stop_after, interval, &ssh_user, key),
        Commands::Bench {
            name,
            seconds,
            json,
        } => bench::run(&name, seconds, json),
        Commands::Soak {
            name,
            minutes,
            json,
        } => bench::soak(&name, minutes, json),
        Commands::Accept {
            name,
            ssh_user,
            key,
            app,
            perf_seconds,
            soak_minutes,
            json,
        } => accept_command(
            &name,
            &ssh_user,
            key,
            &app,
            perf_seconds,
            soak_minutes,
            json,
        ),
        Commands::Update { command } => update_command(command),
        Commands::Diagnose {
            name,
            ssh_user,
            key,
            output,
            json,
        } => diagnose::run(&name, &ssh_user, key, output, json),
        Commands::Version => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            Ok(true)
        }
    }
}

fn reims_ctl(backend_override: Option<&std::path::Path>) -> Result<ReimsCtl> {
    if let Some(backend) = backend_override {
        return ReimsCtl::in_backend(backend)
            .ok_or_else(|| anyhow::anyhow!("{} has no bin/reims-ctl", backend.display()));
    }
    let paths = Paths::discover().context("cannot find the per-user state root")?;
    ReimsCtl::discover(&paths).context("reims-ctl is not installed; run `macxvm backend build`")
}

fn load_settings() -> Result<macxvm_backend::UserSettings> {
    let paths = Paths::discover().context("cannot find the per-user state root")?;
    Ok(macxvm_backend::SettingsStore::for_paths(&paths).load())
}

fn require_desktop_session(command: &str) -> Result<()> {
    if crate::doctor::desktop_session().is_none() {
        anyhow::bail!("no Wayland or X11 session; run `{command}` from the desktop");
    }
    Ok(())
}

fn wait_until(
    attempts: u32,
    interval: std::time::Duration,
    mut done: impl FnMut() -> bool,
) -> bool {
    for _ in 0..attempts {
        if done() {
            return true;
        }
        std::thread::sleep(interval);
    }
    done()
}

fn count_app_windows(
    target: &SshTarget,
    bundle_id: &str,
) -> Result<usize, macxvm_guest::GuestError> {
    Ok(macxvm_guest::apps::list_windows(target)?
        .iter()
        .filter(|window| window.bundle_id == bundle_id)
        .count())
}

fn wait_for_app_window(
    target: &SshTarget,
    bundle_id: &str,
    attempts: u32,
) -> Result<usize, macxvm_guest::GuestError> {
    let mut found = 0;
    for _ in 0..attempts {
        found = count_app_windows(target, bundle_id)?;
        if found > 0 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    Ok(found)
}

fn bundle_slug(bundle_id: &str) -> String {
    bundle_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

struct CreateRequest<'a> {
    name: &'a str,
    macos: &'a str,
    cpus: Option<u32>,
    memory: Option<&'a str>,
    disk_size: Option<&'a str>,
    ssh_port: Option<u16>,
    gpu: Option<&'a str>,
    displays: Option<u32>,
    resolution: Option<&'a str>,
    audio: Option<bool>,
    network: Option<bool>,
    mac: Option<&'a str>,
    start: bool,
    no_vnc: bool,
}

fn create_vm(
    backend_override: Option<&std::path::Path>,
    request: CreateRequest<'_>,
) -> Result<bool> {
    let ctl = reims_ctl(backend_override)?;
    let port = request.ssh_port.unwrap_or_else(free_port);
    let flags = macxvm_backend::reims::VmFlags {
        macos: Some(request.macos.to_string()),
        cpus: request.cpus,
        memory: request.memory.map(str::to_string),
        disk_size: request.disk_size.map(str::to_string),
        ssh_port: Some(port),
        gpu: request.gpu.map(str::to_string),
        displays: request.displays,
        resolution: request.resolution.map(str::to_string),
        audio: request.audio.map(|value| value.to_string()),
        network: request.network.map(|value| value.to_string()),
        mac: request.mac.map(str::to_string),
        ..macxvm_backend::reims::VmFlags::default()
    };
    print!("{}", ctl.create_owned(request.name, &flags.args())?);
    let vm = VmPaths::discover(request.name)?;
    if !request.no_vnc {
        if vm
            .vnc_socket
            .to_string_lossy()
            .contains(char::is_whitespace)
        {
            anyhow::bail!("the VNC socket path contains a space; choose another VM directory");
        }
        let extra = format!("-vnc unix:{}", vm.vnc_socket.display());
        ctl.set_owned(
            request.name,
            &[
                "--env".into(),
                "REIMS_VGPU_WINDOW=0".into(),
                "--extra-args".into(),
                extra,
            ],
        )?;
        println!("VNC: {}", vm.vnc_socket.display());
    }
    if port != 0 {
        println!("SSH: 127.0.0.1:{port}");
    }
    if request.start {
        if !vm.is_running() {
            reset_vnc_socket(&vm)?;
        }
        print!("{}", ctl.start(request.name)?);
    }
    Ok(true)
}

fn reset_vnc_socket(vm: &VmPaths) -> Result<()> {
    let _ = std::fs::remove_file(&vm.vnc_socket);
    if let Some(parent) = vm.vnc_socket.parent() {
        std::fs::create_dir_all(parent)?;
    }
    Ok(())
}

fn free_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0))
        .and_then(|listener| listener.local_addr())
        .map(|addr| addr.port())
        .unwrap_or(2222)
}

fn print_logs(name: &str, serial: bool, lines: usize) -> Result<bool> {
    let vm = VmPaths::discover(name)?;
    let path = if serial { &vm.serial_log } else { &vm.qemu_log };
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("no log at {}; start the VM first", path.display()))?;
    println!("{}", path.display());
    let lines = lines.clamp(1, 10_000);
    let all: Vec<&str> = text.lines().collect();
    for line in all.iter().skip(all.len().saturating_sub(lines)) {
        println!("{line}");
    }
    Ok(true)
}

fn daemon_binary() -> Result<PathBuf> {
    macxvm_backend::find_binary(macxvm_backend::DAEMON_BINARY).ok_or_else(|| {
        anyhow::anyhow!(
            "{} is not beside macxvm or on PATH; build the workspace",
            macxvm_backend::DAEMON_BINARY
        )
    })
}

fn daemon_ping(vm: &VmPaths) -> Result<ControlClient> {
    let mut client = ControlClient::connect(&vm.daemon_control)?;
    client.ping()?;
    Ok(client)
}

fn ensure_daemon(name: &str, ssh_user: &str, key: Option<PathBuf>) -> Result<VmPaths> {
    let vm = VmPaths::discover(name)?;
    if !vm.is_running() {
        anyhow::bail!("{name} is not running");
    }
    if daemon_ping(&vm).is_ok() {
        return Ok(vm);
    }
    let paths = Paths::discover().context("cannot find the per-user state root")?;
    let key = key.unwrap_or_else(|| paths.ssh_key());
    if !key.is_file() {
        anyhow::bail!("SSH key {} is missing; run `macxvm ssh-key`", key.display());
    }
    if let Some(parent) = vm.daemon_log.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&vm.daemon_log)
        .with_context(|| format!("open {}", vm.daemon_log.display()))?;
    let stderr = log.try_clone()?;
    let mut command = std::process::Command::new(daemon_binary()?);
    command
        .arg("--vm")
        .arg(name)
        .arg("--ssh-user")
        .arg(ssh_user)
        .arg("--key")
        .arg(&key)
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(stderr);
    unsafe {
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let mut child = command.spawn().context("start macxvm-daemon")?;
    for _ in 0..50 {
        if daemon_ping(&vm).is_ok() {
            return Ok(vm);
        }
        if let Some(status) = child.try_wait()? {
            anyhow::bail!(
                "macxvm-daemon exited ({status}); see {}",
                vm.daemon_log.display()
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    anyhow::bail!(
        "macxvm-daemon did not answer; see {}",
        vm.daemon_log.display()
    )
}

fn recover_command(name: &str, json: bool) -> Result<bool> {
    let vm = VmPaths::discover(name)?;
    let recovery = vm.reconcile()?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "vm": name,
                "running": recovery.running,
                "cleaned": recovery.cleaned,
            }))?
        );
    } else if recovery.running {
        println!("{name}: QEMU is running; no stale files removed");
    } else if recovery.cleaned.is_empty() {
        println!("{name}: clean");
    } else {
        println!("{name}: removed {} stale file(s)", recovery.cleaned.len());
        for path in recovery.cleaned {
            println!("  {}", path.display());
        }
    }
    Ok(true)
}

fn daemon_command(command: DaemonCommands) -> Result<bool> {
    match command {
        DaemonCommands::Start {
            name,
            ssh_user,
            key,
        } => {
            let vm = ensure_daemon(&name, &ssh_user, key)?;
            println!("daemon: {}", vm.daemon_control.display());
            println!("frames: {}", vm.daemon_frames.display());
        }
        DaemonCommands::Stop { name } => {
            let vm = VmPaths::discover(&name)?;
            let Ok(mut client) = ControlClient::connect(&vm.daemon_control) else {
                println!("{name}: daemon is not running");
                return Ok(true);
            };
            client.shutdown()?;
            if wait_until(50, std::time::Duration::from_millis(100), || {
                ControlClient::connect(&vm.daemon_control).is_err()
            }) {
                println!("{name}: daemon stopped");
                return Ok(true);
            }
            anyhow::bail!("the daemon did not stop");
        }
        DaemonCommands::Status { name } => {
            let vm = VmPaths::discover(&name)?;
            let mut client = ControlClient::connect(&vm.daemon_control)
                .with_context(|| format!("{name}: daemon is not running"))?;
            let status = client.status()?;
            println!("daemon: running");
            println!("{}", serde_json::to_string_pretty(&status)?);
        }
    }
    Ok(true)
}

fn stop_vm(backend_override: Option<&std::path::Path>, name: &str, force: bool) -> Result<bool> {
    let ctl = reims_ctl(backend_override)?;
    let vm = VmPaths::discover(name)?;
    if let Ok(mut client) = daemon_ping(&vm) {
        if force {
            client.quit()?;
        } else {
            client.powerdown()?;
            if !wait_until(300, std::time::Duration::from_millis(100), || {
                !vm.is_running()
            }) {
                anyhow::bail!(
                    "the guest did not shut down; answer its prompt or use `macxvm stop {name} --force`"
                );
            }
            if let Err(error) = client.shutdown() {
                eprintln!("{name}: daemon shutdown: {error}");
            }
            println!("{name} stopped");
            return Ok(true);
        }
        wait_until(100, std::time::Duration::from_millis(100), || {
            !vm.is_running()
        });
        if let Err(error) = client.shutdown() {
            eprintln!("{name}: daemon shutdown: {error}");
        }
        return Ok(true);
    }
    if force {
        print!("{}", ctl.stop_force(name)?);
    } else {
        print!("{}", ctl.stop(name)?);
    }
    Ok(true)
}

fn auto(
    name: &str,
    ssh_user: &str,
    guest_user: Option<&str>,
    key: Option<PathBuf>,
    open: bool,
) -> Result<bool> {
    let paths = Paths::discover()?;
    let key = key.unwrap_or_else(|| paths.ssh_key());
    let guest_user = guest_user.unwrap_or(ssh_user);
    loop {
        let vm = match VmPaths::discover(name) {
            Ok(vm) => vm,
            Err(_) => {
                println!("auto: waiting for VM {name}");
                std::thread::sleep(std::time::Duration::from_secs(5));
                continue;
            }
        };
        if !vm.is_running() {
            println!("auto: waiting for {name} to run");
            std::thread::sleep(std::time::Duration::from_secs(5));
            continue;
        }
        let Some(port) = vm.ssh_port() else {
            anyhow::bail!("{name} has no SSH forward");
        };
        if !key.is_file() {
            anyhow::bail!("SSH key {} is missing; run macxvm ssh-key", key.display());
        }
        let target = SshTarget::loopback(port, ssh_user, key.clone());
        if target.run_command("true").is_err() {
            println!("auto: enable Remote Login and add the key; waiting");
            std::thread::sleep(std::time::Duration::from_secs(5));
            continue;
        }
        provision(
            name,
            ssh_user,
            Some(key.clone()),
            Some(guest_user),
            None,
            false,
            false,
        )?;
        ensure_daemon(name, ssh_user, Some(key.clone()))?;
        match cached_apps(&target, name, true) {
            Ok(_) => println!("auto: provisioned, daemon started, app library refreshed"),
            Err(error) => eprintln!("auto: app library refresh: {error}"),
        }
        if open {
            let exe = std::env::current_exe()?;
            let _ = std::process::Command::new(&exe)
                .args(["apps", "--name", name, "open"])
                .spawn();
            println!("auto: opened the app-window host");
        }
        return Ok(true);
    }
}

fn setup(name: &str) -> Result<bool> {
    let mut state = SetupState::new();
    if !doctor::run(false, None)? {
        println!("\nnext: {}", state.next_step());
        return Ok(false);
    }
    state.advance(SetupEvent::HostPassed)?;
    let paths = Paths::discover().context("cannot find the per-user state root")?;
    if Backend::current(&paths).is_err() {
        println!("\nnext: {}", state.next_step());
        return Ok(false);
    }
    state.advance(SetupEvent::BackendBuilt)?;
    let Ok(vm) = VmPaths::discover(name) else {
        println!("\nnext: {}", state.next_step());
        return Ok(false);
    };
    state.advance(SetupEvent::MachineCreated)?;
    if !vm.is_running() {
        println!("\nnext: macxvm start {name}");
        return Ok(false);
    }
    state.advance(SetupEvent::InstallerBooted)?;
    if paths.provision_marker(name).is_file() {
        state.advance(SetupEvent::Provisioned)?;
        println!();
        println!("guest {name} is provisioned. Next: `macxvm apps` (Phase 3).");
        return Ok(true);
    }
    println!();
    println!("next: {}", state.next_step());
    println!("or run `macxvm desktop {name}` now to finish the macOS installer.");
    Ok(true)
}

struct ControlRuntime {
    client: ControlClient,
}

impl crate::supervisor::RuntimeControl for ControlRuntime {
    fn pause(&mut self) -> Result<(), String> {
        self.client.pause().map(|_| ()).map_err(|e| e.to_string())
    }
    fn resume(&mut self) -> Result<(), String> {
        self.client.resume().map(|_| ()).map_err(|e| e.to_string())
    }
    fn stop(&mut self) -> Result<(), String> {
        self.client
            .powerdown()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

struct QmpControl {
    qmp: macxvm_qmp::QmpClient<std::os::unix::net::UnixStream>,
}

impl crate::supervisor::RuntimeControl for QmpControl {
    fn pause(&mut self) -> Result<(), String> {
        self.qmp.pause().map(|_| ()).map_err(|e| e.to_string())
    }
    fn resume(&mut self) -> Result<(), String> {
        self.qmp.resume().map(|_| ()).map_err(|e| e.to_string())
    }
    fn stop(&mut self) -> Result<(), String> {
        self.qmp.powerdown().map(|_| ()).map_err(|e| e.to_string())
    }
}

fn idle(
    name: &str,
    pause_after: Option<u64>,
    stop_after: Option<u64>,
    interval: Option<u64>,
    ssh_user: &str,
    key: Option<PathBuf>,
) -> Result<bool> {
    let paths = Paths::discover()?;
    let settings = macxvm_backend::SettingsStore::for_paths(&paths).load();
    if !settings.pause_idle {
        println!("pause_idle is disabled in settings; not running the idle supervisor");
        return Ok(true);
    }
    let pause_after = pause_after.unwrap_or(settings.idle_pause_after);
    let stop_after = stop_after.unwrap_or(settings.idle_stop_after);
    let interval = interval.unwrap_or(5);
    let vm = VmPaths::discover(name)?;
    if !vm.is_running() {
        anyhow::bail!("{name} is not running");
    }
    if daemon_ping(&vm).is_ok() {
        return idle_via_daemon(name, pause_after, stop_after, interval);
    }
    let target = ssh_target(name, ssh_user, key)?;
    let mut qmp = connect_unix(&vm.qmp_socket)
        .with_context(|| format!("connect to {}", vm.qmp_socket.display()))?;
    qmp.handshake()?;
    let supervisor = supervisor(pause_after, stop_after, QmpControl { qmp })?;
    idle_loop(
        supervisor,
        interval,
        &format!(
            "idle: pause after {pause_after}s, stop after {stop_after}s; QMP is owned here, \
             so do not run the desktop/app window host at the same time"
        ),
        |_| {
            macxvm_guest::apps::list_windows(&target)
                .map(|windows| windows.len())
                .map_err(|e| e.to_string())
        },
        |_| macxvm_guest::apps::installer_running(&target).unwrap_or(true),
    )
}

fn supervisor<C: crate::supervisor::RuntimeControl>(
    pause_after: u64,
    stop_after: u64,
    control: C,
) -> Result<crate::supervisor::Supervisor<C>> {
    let mut machine = crate::state::RuntimeMachine::new(
        crate::state::IdlePolicy {
            pause_after: std::time::Duration::from_secs(pause_after),
            stop_after: std::time::Duration::from_secs(stop_after),
        },
        0,
    );
    machine.apply(crate::state::RuntimeEvent::Start)?;
    machine.apply(crate::state::RuntimeEvent::Started)?;
    Ok(crate::supervisor::Supervisor::new(machine, control))
}

fn idle_loop<C: crate::supervisor::RuntimeControl>(
    mut supervisor: crate::supervisor::Supervisor<C>,
    interval: u64,
    banner: &str,
    windows: impl Fn(&mut C) -> Result<usize, String>,
    installer: impl Fn(&mut C) -> bool,
) -> Result<bool> {
    println!("{banner}");
    let now = std::time::Instant::now();
    let mut last_error = String::new();
    loop {
        let seconds = now.elapsed().as_secs();
        let windows = match windows(supervisor.control_mut()) {
            Ok(count) => count,
            Err(text) => {
                if text != last_error {
                    eprintln!("idle: window reporter: {text}");
                    last_error = text;
                }
                1
            }
        };
        let installer = installer(supervisor.control_mut());
        if installer {
            supervisor.mark_activity(seconds);
        }
        let effective = if windows == 0 && !installer { 0 } else { 1 };
        let action = supervisor
            .poll(seconds, effective)
            .map_err(|e| anyhow::anyhow!(e))?;
        if let Some(action) = action {
            println!("idle: {action:?} at {seconds}s");
            if matches!(action, crate::state::Action::Stop) {
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(interval.max(1)));
    }
    Ok(true)
}

#[derive(Debug, Clone, serde::Serialize)]
struct AcceptCheck {
    id: String,
    status: String,
    evidence: String,
}

impl AcceptCheck {
    fn new(id: &str, status: &str, evidence: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            status: status.into(),
            evidence: evidence.into(),
        }
    }

    fn pass(id: &str, evidence: impl Into<String>) -> Self {
        Self::new(id, "pass", evidence)
    }

    fn fail(id: &str, evidence: impl Into<String>) -> Self {
        Self::new(id, "fail", evidence)
    }

    fn skip(id: &str, evidence: impl Into<String>) -> Self {
        Self::new(id, "skip", evidence)
    }
}

fn checked<T, E: std::fmt::Display>(
    id: &str,
    result: Result<T, E>,
    verdict: impl FnOnce(T) -> (bool, String),
) -> AcceptCheck {
    match result {
        Ok(value) => {
            let (ok, evidence) = verdict(value);
            AcceptCheck::new(id, if ok { "pass" } else { "fail" }, evidence)
        }
        Err(error) => AcceptCheck::fail(id, error.to_string()),
    }
}

fn accept_command(
    name: &str,
    ssh_user: &str,
    key: Option<PathBuf>,
    app: &str,
    perf_seconds: u64,
    soak_minutes: f64,
    json: bool,
) -> Result<bool> {
    let mut checks = Vec::new();
    let paths = Paths::discover().context("cannot find the per-user state root")?;

    checks.push(checked(
        "backend",
        macxvm_backend::ops::verify(&paths),
        |report| {
            (
                report.ok(),
                format!(
                    "{} checks at {}",
                    report.checks.len(),
                    report.backend.display()
                ),
            )
        },
    ));

    let doctor = crate::doctor::collect(Some(&paths), None);
    for id in ["session", "vulkan", "nvidia"] {
        match doctor.checks.iter().find(|check| check.id == id) {
            Some(check) => checks.push(AcceptCheck::new(
                id,
                &format!("{:?}", check.status).to_lowercase(),
                check.evidence.clone(),
            )),
            None => checks.push(AcceptCheck::fail(id, "the doctor has no such check")),
        }
    }

    let vm = match VmPaths::discover(name) {
        Ok(vm) => vm,
        Err(error) => {
            checks.push(AcceptCheck::fail("vm", error.to_string()));
            return finish_accept(name, checks, json);
        }
    };
    checks.push(if vm.is_running() {
        AcceptCheck::pass("vm", "running")
    } else {
        AcceptCheck::fail("vm", "not running")
    });
    if !vm.is_running() {
        return finish_accept(name, checks, json);
    }
    let target = ssh_target(name, ssh_user, key)?;

    checks.push(checked(
        "app-library",
        macxvm_guest::apps::list(&target),
        |apps| (!apps.is_empty(), format!("{} apps", apps.len())),
    ));

    checks.push(match macxvm_guest::apps::launch(&target, app) {
        Ok(()) => match wait_for_app_window(&target, app, 8) {
            Ok(windows) => AcceptCheck::new(
                "app-launch",
                if windows > 0 { "pass" } else { "fail" },
                format!("{app}: {windows} window(s)"),
            ),
            Err(error) => AcceptCheck::fail("app-launch", error.to_string()),
        },
        Err(error) => AcceptCheck::fail("app-launch", error.to_string()),
    });

    let token = format!("macxvm-accept-{}", macxvm_backend::unix_now());
    let clipboard = macxvm_guest::clipboard::set(&target, &token)
        .and_then(|_| macxvm_guest::clipboard::get(&target));
    checks.push(checked("clipboard", clipboard, |text| {
        (text == token, "text round trip".to_string())
    }));

    checks.push(match macxvm_guest::audio::status(&target) {
        Ok(devices) if devices.is_empty() => AcceptCheck::fail("audio", "no guest audio devices"),
        Ok(devices) => AcceptCheck::pass(
            "audio",
            format!(
                "{} output, {} input",
                devices.outputs.len(),
                devices.inputs.len()
            ),
        ),
        Err(error) => AcceptCheck::fail("audio", error.to_string()),
    });

    checks.push(match macxvm_guest::xcode::status(&target) {
        Ok(status) if status.present && status.simulators > 0 => AcceptCheck::pass(
            "xcode",
            format!("{}; {} simulator(s)", status.version, status.simulators),
        ),
        Ok(status) if status.present => AcceptCheck::fail(
            "xcode",
            format!("{}; no available simulators", status.version),
        ),
        Ok(_) => AcceptCheck::fail("xcode", "Xcode is not installed"),
        Err(error) => AcceptCheck::fail("xcode", error.to_string()),
    });

    checks.push(checked(
        "metal",
        macxvm_guest::metal::triangle(&target),
        |probe| (probe.ok, probe.evidence),
    ));

    if perf_seconds > 0 {
        match crate::bench::measure(name, perf_seconds) {
            Ok(measurement) => {
                let fps = format!(
                    "{:.1} fps, max gap {} ms",
                    measurement.fps, measurement.max_gap_ms
                );
                checks.push(if measurement.fps_ok() {
                    AcceptCheck::pass("fps", fps)
                } else {
                    AcceptCheck::fail("fps", fps)
                });
                let latency = measurement
                    .median_latency_ms
                    .map(|ms| format!("{ms:.1} ms median"))
                    .unwrap_or_else(|| "no frame followed an input".into());
                checks.push(if measurement.latency_ok() {
                    AcceptCheck::pass("input-latency", latency)
                } else {
                    AcceptCheck::fail("input-latency", latency)
                });
            }
            Err(error) => checks.push(AcceptCheck::fail("performance", error.to_string())),
        }
    }

    if soak_minutes > 0.0 {
        checks.push(checked(
            "soak",
            crate::bench::soak(name, soak_minutes, true),
            |_| (true, format!("{soak_minutes} minute(s); report written")),
        ));
    }

    checks.push(checked("crash-recovery", vm.reconcile(), |recovery| {
        (
            true,
            if recovery.running {
                "QEMU live, nothing stale".to_string()
            } else {
                format!("cleaned {} stale file(s)", recovery.cleaned.len())
            },
        )
    }));

    match macxvm_share::ShareSet::load(&paths.shares_file())? {
        Some(set) => match set.entries.iter().find(|entry| !entry.readonly) {
            Some(entry) => checks.push(checked(
                "share",
                share_roundtrip(&target, entry, &set.token),
                |evidence| (true, evidence),
            )),
            None => checks.push(AcceptCheck::skip("share", "no read-write share configured")),
        },
        None => checks.push(AcceptCheck::skip("share", "no shares configured")),
    }

    finish_accept(name, checks, json)
}

fn share_roundtrip(
    target: &SshTarget,
    entry: &macxvm_share::ShareEntry,
    token: &str,
) -> Result<String> {
    let config = macxvm_share::ShareConfig::loopback(entry.path.clone(), token.to_string());
    let server = macxvm_share::ShareServer::bind(config)?;
    let port = server.local_addr()?.port();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_thread = stop.clone();
    let handle = std::thread::spawn(move || {
        if let Err(error) = server.serve_until(stop_thread) {
            eprintln!("accept share: {error}");
        }
    });
    let nonce = format!("macxvm-accept-{}", macxvm_backend::unix_now());
    let probe = macxvm_share::ShareEntry {
        name: "macxvm-accept".into(),
        port,
        ..entry.clone()
    };
    let script = format!(
        "set -eu\ntrap 'umount \"{}\" >/dev/null 2>&1 || true' EXIT\n{}\nprintf '%s' '{nonce}' > \"$TARGET/accept.txt\"\necho SHARE_WRITE\n",
        macxvm_share::ShareSet::guest_target(&probe),
        macxvm_share::ShareSet::mount_script(&probe, token),
    );
    let result = target.run_script(&script);
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let _ = handle.join();
    let output = result?;
    if !output.contains("SHARE_WRITE") {
        anyhow::bail!("guest did not write through the share");
    }
    let path = entry.path.join("accept.txt");
    let mut found = None;
    for _ in 0..20 {
        if let Ok(text) = std::fs::read_to_string(&path) {
            found = Some(text);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let _ = std::fs::remove_file(&path);
    match found {
        Some(text) if text == nonce => Ok("guest wrote and host read accept.txt".into()),
        Some(_) => anyhow::bail!("share file content mismatch"),
        None => anyhow::bail!("host did not see accept.txt under the share"),
    }
}

fn finish_accept(name: &str, checks: Vec<AcceptCheck>, json: bool) -> Result<bool> {
    let ok = checks.iter().all(|check| check.status != "fail");
    let report = serde_json::json!({
        "schema": "macxvm-acceptance-v1",
        "vm": name,
        "generated_at": macxvm_backend::unix_now(),
        "ok": ok,
        "checks": checks,
    });
    let paths = Paths::discover()?;
    let dir = paths.acceptance_dir();
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{name}-{}.json", report["generated_at"]));
    std::fs::write(&path, serde_json::to_vec_pretty(&report)?)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        for check in &checks {
            println!("[{:>4}] {:<14} {}", check.status, check.id, check.evidence);
        }
        println!("report: {}", path.display());
    }
    Ok(ok)
}

fn update_command(command: UpdateCommands) -> Result<bool> {
    let (manifest_path, public_key_path) = match &command {
        UpdateCommands::Check {
            manifest,
            public_key,
            ..
        }
        | UpdateCommands::Apply {
            manifest,
            public_key,
            ..
        } => (manifest, public_key),
    };
    let public_key = std::fs::read_to_string(public_key_path)
        .with_context(|| format!("read {}", public_key_path.display()))?;
    let raw = std::fs::read(manifest_path)
        .with_context(|| format!("read {}", manifest_path.display()))?;
    let manifest = macxvm_backend::UpdateManifest::parse(&raw)?;
    manifest.verify(&public_key)?;
    let current = env!("CARGO_PKG_VERSION");
    match command {
        UpdateCommands::Check { json, .. } => {
            let available = manifest.version != current;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "current": current,
                        "available": manifest.version,
                        "update_available": available,
                        "notes": manifest.notes,
                    }))?
                );
            } else if available {
                println!("update available: {current} -> {}", manifest.version);
                if !manifest.notes.is_empty() {
                    println!("{}", manifest.notes);
                }
            } else {
                println!("up to date: {current}");
            }
            Ok(true)
        }
        UpdateCommands::Apply { yes, .. } => {
            if manifest.version == current {
                println!("up to date: {current}");
                return Ok(true);
            }
            if !yes {
                println!(
                    "would update {current} -> {}; rerun with --yes",
                    manifest.version
                );
                return Ok(true);
            }
            let paths = Paths::discover()?;
            let settings = macxvm_backend::SettingsStore::for_paths(&paths).load();
            if let Ok(vm) = VmPaths::discover(&settings.vm) {
                if vm.is_running() {
                    anyhow::bail!("{} is running; stop the VM before updating", settings.vm);
                }
            }
            match std::process::Command::new("pgrep")
                .args(["-x", macxvm_backend::DAEMON_BINARY])
                .status()
            {
                Ok(status) if status.success() => {
                    anyhow::bail!("macxvm-daemon is running; stop it before updating")
                }
                Ok(_) => {}
                Err(error) => anyhow::bail!(
                    "cannot check for {}: {error}",
                    macxvm_backend::DAEMON_BINARY
                ),
            }
            let bytes = fetch_update(&manifest.url)?;
            manifest.check_hash(&bytes)?;
            let executable = std::env::current_exe().context("current executable")?;
            manifest.replace_executable(&bytes, &executable)?;
            println!(
                "updated {} -> {}; restart macxvm",
                current, manifest.version
            );
            Ok(true)
        }
    }
}

fn fetch_update(url: &str) -> Result<Vec<u8>> {
    if let Some((scheme, _)) = url.split_once("://") {
        if scheme != "https" && scheme != "file" {
            anyhow::bail!("update URLs must use https, file, or a local path");
        }
    }
    if let Some(path) = url.strip_prefix("file://") {
        return std::fs::read(path).with_context(|| format!("read {path}"));
    }
    if !url.contains("://") {
        return std::fs::read(url).with_context(|| format!("read {url}"));
    }
    let output = std::process::Command::new("curl")
        .args([
            "--fail",
            "--location",
            "--silent",
            "--show-error",
            "--max-filesize",
            "104857600",
            url,
        ])
        .output()
        .context("run curl for the update artifact")?;
    if !output.status.success() {
        anyhow::bail!(
            "curl failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(output.stdout)
}

fn devices_command(backend_override: Option<&std::path::Path>, name: &str) -> Result<bool> {
    let ctl = reims_ctl(backend_override)?;
    println!("[[settings]]");
    print!("{}", ctl.show(name)?);
    println!("[[gpus]]");
    print!("{}", ctl.gpus()?);
    match ctl.usb(Some(name), &[], &[]) {
        Ok(out) => {
            println!("[[usb]]");
            print!("{out}");
        }
        Err(error) => eprintln!("usb: {error}"),
    }
    Ok(true)
}

fn idle_via_daemon(name: &str, pause_after: u64, stop_after: u64, interval: u64) -> Result<bool> {
    let vm = VmPaths::discover(name)?;
    let client = daemon_ping(&vm)?;
    let supervisor = supervisor(pause_after, stop_after, ControlRuntime { client })?;
    idle_loop(
        supervisor,
        interval,
        &format!("idle: pause after {pause_after}s, stop after {stop_after}s through the daemon"),
        |control| {
            control
                .client
                .windows()
                .map(|windows| windows.len())
                .map_err(|e| e.to_string())
        },
        |control| control.client.installer().unwrap_or(true),
    )
}

fn settings_command(
    command: SettingsCommands,
    backend_override: Option<&std::path::Path>,
) -> Result<bool> {
    let paths = Paths::discover()?;
    let store = macxvm_backend::SettingsStore::for_paths(&paths);
    match command {
        SettingsCommands::Show { name } => {
            let settings = store.load();
            println!("[[macxvm]]");
            println!("vm: {}", settings.vm);
            println!("pause_idle: {}", settings.pause_idle);
            println!("idle_pause_after: {}", settings.idle_pause_after);
            println!("idle_stop_after: {}", settings.idle_stop_after);
            println!("start_at_login: {}", settings.start_at_login);
            println!(
                "modifier: {}",
                if settings.super_is_command {
                    "command"
                } else {
                    "windows"
                }
            );
            match reims_ctl(backend_override) {
                Ok(ctl) => {
                    println!("[[reims-ctl]]");
                    print!("{}", ctl.show(&name)?);
                }
                Err(error) => println!("reims-ctl: {error}"),
            }
        }
        SettingsCommands::Gui => {
            require_desktop_session("macxvm settings gui")?;
            macxvm_ui::run_settings_gui(paths.settings_file()).map_err(|e| anyhow::anyhow!(e))?;
        }
        SettingsCommands::Set(args) => {
            let name = args.name.clone();
            let mut settings = store.load();
            settings.vm = name.clone();
            let mut local = false;
            if let Some(value) = args.pause_idle {
                settings.pause_idle = value;
                local = true;
            }
            if let Some(value) = args.idle_pause {
                settings.idle_pause_after = value;
                local = true;
            }
            if let Some(value) = args.idle_stop {
                settings.idle_stop_after = value;
                local = true;
            }
            if let Some(value) = args.start_at_login {
                settings.start_at_login = value;
                local = true;
            }
            if let Some(value) = args.modifier {
                settings.super_is_command = match value.as_str() {
                    "command" | "super" => true,
                    "windows" | "ctrl" => false,
                    other => anyhow::bail!("modifier must be command or windows, not {other}"),
                };
                local = true;
            }
            if local {
                store.save(&settings)?;
                store.apply_autostart(&settings)?;
                println!("local settings saved");
            }

            let flags = macxvm_backend::reims::VmFlags {
                cpus: args.cpus,
                memory: args.memory,
                audio: args.audio.map(|value| value.to_string()),
                audio_backend: args.audio_backend,
                network: args.network.map(|value| value.to_string()),
                ssh_port: args.ssh_port,
                gpu: args.gpu,
                displays: args.displays,
                resolution: args.resolution,
                disk_controller: args.disk_controller,
                mac: args.mac,
                borderless: args.borderless,
                capture: args.capture,
                logs: args.logs,
                log_level: args.log_level,
                stop_timeout: args.stop_timeout,
                env: args.env,
                extra_args: args.extra_args,
                ..macxvm_backend::reims::VmFlags::default()
            };
            let reims = flags.args();
            if reims.is_empty() {
                if !local {
                    anyhow::bail!("nothing to set");
                }
            } else {
                let ctl = reims_ctl(backend_override)?;
                print!("{}", ctl.set_owned(&name, &reims)?);
                println!("reims-ctl settings apply at the next start");
            }
        }
    }
    Ok(true)
}

fn camera_command(
    backend_override: Option<&std::path::Path>,
    command: CameraCommands,
) -> Result<bool> {
    match command {
        CameraCommands::List => {
            let cameras = macxvm_backend::camera::list();
            if cameras.is_empty() {
                println!("no V4L2 cameras found");
            }
            for camera in cameras {
                println!(
                    "{}\t{}\t{}",
                    camera.device,
                    camera.name,
                    camera.usb_id.as_deref().unwrap_or("not USB-backed")
                );
            }
        }
        CameraCommands::Attach { name, device } => {
            let cameras = macxvm_backend::camera::list();
            let camera = macxvm_backend::camera::find(&cameras, &device)
                .ok_or_else(|| anyhow::anyhow!("no camera named {device}"))?;
            let usb_id = camera.usb_id.as_deref().ok_or_else(|| {
                anyhow::anyhow!(
                    "{} is not USB-backed; reims-ctl can only pass USB cameras, not a V4L2-only virtual device",
                    camera.device
                )
            })?;
            let ctl = reims_ctl(backend_override)?;
            print!("{}", ctl.usb(Some(&name), &[usb_id.to_string()], &[])?);
        }
        CameraCommands::Detach { name, device } => {
            let cameras = macxvm_backend::camera::list();
            let camera = macxvm_backend::camera::find(&cameras, &device)
                .ok_or_else(|| anyhow::anyhow!("no camera named {device}"))?;
            let usb_id = camera
                .usb_id
                .as_deref()
                .ok_or_else(|| anyhow::anyhow!("{} is not USB-backed", camera.device))?;
            let ctl = reims_ctl(backend_override)?;
            print!("{}", ctl.usb(Some(&name), &[], &[usb_id.to_string()])?);
        }
    }
    Ok(true)
}

fn audio_command(
    command: AudioCommands,
    name: &str,
    ssh_user: &str,
    key: Option<PathBuf>,
) -> Result<bool> {
    match command {
        AudioCommands::Gui => {
            require_desktop_session("macxvm audio gui")?;
            macxvm_ui::run_audio_settings().map_err(|e| anyhow::anyhow!(e))?;
        }
        AudioCommands::Status => {
            let target = ssh_target(name, ssh_user, key)?;
            let devices = macxvm_guest::audio::status(&target)?;
            if devices.is_empty() {
                println!("no guest audio devices; set `macxvm settings set {name} --audio true --audio-backend pipewire`");
            }
            for device in devices.outputs {
                println!("output\t{device}");
            }
            for device in devices.inputs {
                println!("input\t{device}");
            }
        }
    }
    Ok(true)
}

fn clipboard_command(
    command: ClipboardCommands,
    name: &str,
    ssh_user: &str,
    key: Option<PathBuf>,
) -> Result<bool> {
    let target = ssh_target(name, ssh_user, key)?;
    match command {
        ClipboardCommands::Get => {
            print!("{}", macxvm_guest::clipboard::get(&target)?);
            Ok(true)
        }
        ClipboardCommands::Set { text } => {
            macxvm_guest::clipboard::set(&target, &text)?;
            println!("clipboard set");
            Ok(true)
        }
        ClipboardCommands::Watch => {
            let mut last = None;
            loop {
                let text = macxvm_guest::clipboard::get(&target)?;
                if last.as_deref() != Some(text.as_str()) {
                    print!("{text}");
                    last = Some(text);
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        }
        ClipboardCommands::Sync => {
            use macxvm_guest::clipboard::{ClipboardState, Direction};
            let mut state = ClipboardState::default();
            loop {
                let host = read_host_clipboard();
                let guest = macxvm_guest::clipboard::get(&target)?;
                match state.observe(host.as_deref(), &guest) {
                    Some(Direction::ToHost) => write_host_clipboard(&guest)?,
                    Some(Direction::ToGuest) => {
                        if let Some(host) = host.as_deref() {
                            macxvm_guest::clipboard::set(&target, host)?;
                        }
                    }
                    None => {}
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        }
    }
}

fn read_host_clipboard() -> Option<String> {
    for (program, args) in [
        ("wl-paste", vec!["--no-newline"]),
        ("xclip", vec!["-selection", "clipboard", "-o"]),
    ] {
        if let Ok(output) = std::process::Command::new(program).args(args).output() {
            if output.status.success() {
                return Some(String::from_utf8_lossy(&output.stdout).to_string());
            }
        }
    }
    None
}

fn write_host_clipboard(text: &str) -> Result<()> {
    use std::io::Write as _;
    for (program, args) in [
        ("wl-copy", vec![]),
        ("xclip", vec!["-selection", "clipboard"]),
    ] {
        let Ok(mut child) = std::process::Command::new(program)
            .args(args)
            .stdin(std::process::Stdio::piped())
            .spawn()
        else {
            continue;
        };
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(text.as_bytes())?;
        }
        if child.wait()?.success() {
            return Ok(());
        }
    }
    anyhow::bail!("install wl-clipboard or xclip to sync the host clipboard")
}

fn usb_command(
    backend_override: Option<&std::path::Path>,
    name: Option<&str>,
    add: &[String],
    remove: &[String],
) -> Result<bool> {
    let ctl = reims_ctl(backend_override)?;
    print!("{}", ctl.usb(name, add, remove)?);
    Ok(true)
}

fn share_command(command: ShareCommands) -> Result<bool> {
    let paths = Paths::discover().context("cannot find the per-user state root")?;
    let state_path = paths.shares_file();
    let mut set = match macxvm_share::ShareSet::load(&state_path)? {
        Some(set) => set,
        None => {
            let token = macxvm_share::ShareConfig::new_token();
            if token.is_empty() {
                anyhow::bail!("cannot read /dev/urandom for the share token");
            }
            macxvm_share::ShareSet::new(token)
        }
    };
    match command {
        ShareCommands::Add {
            path,
            name,
            readonly,
            port,
        } => {
            let path = std::fs::canonicalize(&path)
                .with_context(|| format!("share path {} does not exist", path.display()))?;
            if !path.is_dir() {
                anyhow::bail!("{} is not a directory", path.display());
            }
            let name = name.unwrap_or_else(|| {
                path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("share")
                    .chars()
                    .map(|c| {
                        if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                            c
                        } else {
                            '-'
                        }
                    })
                    .collect()
            });
            let port = match port {
                Some(port) => port,
                None => set.next_port()?,
            };
            set.add(&name, path.clone(), readonly, port)?;
            set.save(&state_path)?;
            println!(
                "added {name}: {} (readonly: {readonly}, port: {port})",
                path.display()
            );
        }
        ShareCommands::Remove { name } => {
            if !set.remove(&name) {
                anyhow::bail!("no share named {name}");
            }
            set.save(&state_path)?;
            println!("removed {name}");
        }
        ShareCommands::Show => {
            if set.entries.is_empty() {
                println!("no shares; add one with `macxvm share add PATH`");
            }
            for entry in &set.entries {
                println!(
                    "{}\t{}\t{}",
                    entry.name,
                    if entry.readonly {
                        "readonly"
                    } else {
                        "read-write"
                    },
                    entry.path.display()
                );
            }
        }
        ShareCommands::Serve => {
            if set.entries.is_empty() {
                anyhow::bail!("no shares; add one with `macxvm share add PATH`");
            }
            let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            for entry in set.entries {
                let config = macxvm_share::ShareConfig::for_entry(&entry, set.token.clone());
                let port = entry.port;
                let server = macxvm_share::ShareServer::bind(config)?;
                let guest = macxvm_share::ShareSet::guest_url(&set.token, port);
                println!("{}: guest {guest}", entry.name);
                println!(
                    "  mount_webdav -S -v MacXVM-{} {} /Volumes/MacXVM-{}",
                    entry.name, guest, entry.name
                );
                let stop = stop.clone();
                let share_name = entry.name.clone();
                std::thread::spawn(move || {
                    if let Err(error) = server.serve_until(stop) {
                        eprintln!("share {share_name}: {error}");
                    }
                });
            }
            println!("serving on loopback; the guest mounts through 10.0.2.2. Ctrl-C stops.");
            loop {
                std::thread::park();
            }
        }
        ShareCommands::Mount {
            name,
            ssh_user,
            key,
        } => {
            if set.entries.is_empty() {
                anyhow::bail!("no shares; add one with `macxvm share add PATH`");
            }
            let target = ssh_target(&name, &ssh_user, key)?;
            for entry in &set.entries {
                let script = macxvm_share::ShareSet::mount_script(entry, &set.token);
                let output = target.run_script(&script)?;
                if !output.contains(macxvm_share::MOUNTED_MARKER) {
                    anyhow::bail!("share {} did not mount", entry.name);
                }
                println!("mounted {} at ~/MacXVM/{}", entry.name, entry.name);
            }
        }
        ShareCommands::Login {
            name,
            ssh_user,
            key,
        } => {
            if set.entries.is_empty() {
                anyhow::bail!("no shares; add one with `macxvm share add PATH`");
            }
            let target = ssh_target(&name, &ssh_user, key)?;
            let output = target.run_script(&macxvm_share::ShareSet::login_script(&set))?;
            if !output.contains(macxvm_share::SHARE_LOGIN_MARKER) {
                anyhow::bail!("the guest share login agent did not install");
            }
            println!("share login agent installed; it mounts at next login while `macxvm share serve` runs");
        }
    }
    Ok(true)
}

fn ssh_target(name: &str, ssh_user: &str, key: Option<PathBuf>) -> Result<SshTarget> {
    let paths = Paths::discover().context("cannot find the per-user state root")?;
    let key = key.unwrap_or_else(|| paths.ssh_key());
    if !key.is_file() {
        anyhow::bail!(
            "SSH key {} is missing; run `macxvm ssh-key` and add it in the guest",
            key.display()
        );
    }
    let vm = VmPaths::discover(name)?;
    if !vm.is_running() {
        anyhow::bail!("{name} is not running");
    }
    let port = vm.ssh_port().context(
        "the VM has no SSH forward; recreate it with `macxvm create ... --ssh-port PORT`",
    )?;
    Ok(SshTarget::loopback(port, ssh_user, key))
}

fn cached_apps(
    target: &SshTarget,
    name: &str,
    refresh: bool,
) -> Result<Vec<macxvm_guest::apps::AppEntry>> {
    let paths = Paths::discover().context("cannot find the per-user state root")?;
    let cache_path = paths.app_cache(name);
    if !refresh {
        if let Some(cache) = macxvm_guest::apps::AppCache::load(&cache_path) {
            if cache.age_secs() < 3600 {
                eprintln!(
                    "using cached app list ({}s old); --refresh rescans",
                    cache.age_secs()
                );
                return Ok(cache.apps);
            }
        }
    }
    let apps = macxvm_guest::apps::list(target)?;
    macxvm_guest::apps::AppCache::new(apps.clone()).save(&cache_path)?;
    Ok(apps)
}

fn apps_command(
    command: AppsCommands,
    name: &str,
    ssh_user: &str,
    key: Option<PathBuf>,
    refresh: bool,
) -> Result<bool> {
    let key_for_daemon = key.clone();
    let target = ssh_target(name, ssh_user, key)?;
    match command {
        AppsCommands::List => {
            let apps = cached_apps(&target, name, refresh)?;
            if apps.is_empty() {
                println!("no application bundles found");
            }
            for app in apps {
                println!(
                    "{}\t{}\t{}\t{}",
                    app.bundle_id,
                    app.name,
                    if app.built_in { "system" } else { "user" },
                    app.path
                );
            }
        }
        AppsCommands::Launch { bundle_id } => {
            macxvm_guest::apps::launch(&target, &bundle_id)?;
            let found = wait_for_app_window(&target, &bundle_id, 6)?;
            if found == 0 {
                println!(
                    "launched {bundle_id} but no window appeared within 3s; it may be a \
                     menu-bar-only app or still starting. Run `macxvm apps windows`."
                );
            } else {
                println!("launched {bundle_id} ({found} window(s))");
            }
        }
        AppsCommands::Windows => {
            let windows = macxvm_guest::apps::list_windows(&target)?;
            if windows.is_empty() {
                println!("no application windows");
            }
            for window in windows {
                println!(
                    "{}\t{}\t{}x{}+{}+{}\t{}",
                    window.id,
                    window.title,
                    window.bounds.width,
                    window.bounds.height,
                    window.bounds.x,
                    window.bounds.y,
                    window.bundle_id
                );
            }
        }
        AppsCommands::Shortcut { bundle_id } => {
            let paths = Paths::discover().context("cannot find the per-user state root")?;
            let apps = cached_apps(&target, name, refresh)?;
            let app = match apps.iter().find(|app| app.bundle_id == bundle_id) {
                Some(app) => app.clone(),
                None => cached_apps(&target, name, true)?
                    .into_iter()
                    .find(|app| app.bundle_id == bundle_id)
                    .ok_or_else(|| anyhow::anyhow!("no app with bundle ID {bundle_id}"))?,
            };
            let slug = bundle_slug(&bundle_id);
            let icon = paths.icons_dir().join(format!("{slug}.png"));
            let icon = macxvm_guest::apps::fetch_icon(&target, &app.path, &icon)?.then_some(icon);
            let exec = format!(
                "{} apps --name {name} launch {bundle_id}",
                macxvm_backend::CLI_BINARY
            );
            let entry = macxvm_guest::apps::desktop_entry(&app, icon.as_deref(), &exec);
            let data_home = macxvm_backend::paths::xdg_data_home()
                .ok_or_else(|| anyhow::anyhow!("HOME is not set"))?;
            let dir = data_home.join("applications");
            std::fs::create_dir_all(&dir)?;
            let output = dir.join(format!("macxvm-{slug}.desktop"));
            std::fs::write(&output, entry)?;
            println!("{}", output.display());
        }
        AppsCommands::Install { path } => {
            let output = macxvm_guest::install::install(&target, &path)?;
            print!("{output}");
            if !output.contains(macxvm_guest::install::INSTALLED_MARKER) {
                anyhow::bail!("the installer did not report success");
            }
        }
        AppsCommands::Open => {
            require_desktop_session("macxvm apps open")?;
            let vm = ensure_daemon(name, ssh_user, key_for_daemon)?;
            let super_is_command = load_settings()?.super_is_command;
            macxvm_ui::run_app_windows(macxvm_ui::AppWindowsConfig {
                title: format!("MacXVM apps - {name}"),
                control_socket: vm.daemon_control,
                frames_socket: vm.daemon_frames,
                super_is_command,
            })
            .map_err(|error| anyhow::anyhow!(error))?;
        }
    }
    Ok(true)
}

fn desktop(name: &str, ssh_user: &str, key: Option<PathBuf>) -> Result<bool> {
    require_desktop_session("macxvm desktop")?;
    let vm = ensure_daemon(name, ssh_user, key)?;
    let super_is_command = load_settings()?.super_is_command;
    macxvm_ui::run_desktop(macxvm_ui::DesktopConfig {
        title: format!("MacXVM - {name}"),
        control_socket: vm.daemon_control,
        frames_socket: vm.daemon_frames,
        super_is_command,
    })
    .map_err(|error| anyhow::anyhow!(error))?;
    Ok(true)
}

fn provision(
    name: &str,
    ssh_user: &str,
    key: Option<PathBuf>,
    guest_user: Option<&str>,
    password: Option<String>,
    create_user: bool,
    auto_login: bool,
) -> Result<bool> {
    let paths = Paths::discover().context("cannot find the per-user state root")?;
    let key = key.unwrap_or_else(|| paths.ssh_key());
    let public_key = ensure_keypair(&key)?;
    println!("public key: {}", public_path(&key).display());
    println!("{public_key}");
    println!("Add this key in the guest's Remote Login settings if it is not there yet.");
    let vm = VmPaths::discover(name)?;
    if !vm.is_running() {
        anyhow::bail!("{name} is not running; start it and finish the macOS installer first");
    }
    let port = vm.ssh_port().context(
        "the VM has no SSH forward; recreate it with `macxvm create ... --ssh-port PORT`",
    )?;
    let config = ProvisionConfig {
        guest_user: guest_user.unwrap_or(ssh_user).to_string(),
        public_key,
        password,
        create_user,
        auto_login,
    };
    let script = provision_script(&config)?;
    let target = SshTarget::loopback(port, ssh_user, key.clone());
    let output = target.run_script(&script).map_err(|error| {
        anyhow::anyhow!(
            "{error}\nEnable Remote Login in the guest, then add {} to its authorized_keys",
            public_path(&key).display()
        )
    })?;
    if !output.contains(macxvm_guest::provision::PROVISION_OK_MARKER) {
        anyhow::bail!("provisioning did not report success: {}", output.trim());
    }
    let marker = paths.provision_marker(name);
    if let Some(parent) = marker.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&marker, "provisioned\n")?;
    println!("{name} provisioned");
    Ok(true)
}

fn ssh_key(path: Option<PathBuf>) -> Result<bool> {
    let paths = Paths::discover().context("cannot find the per-user state root")?;
    let path = path.unwrap_or_else(|| paths.ssh_key());
    let public = ensure_keypair(&path)?;
    println!("private key: {}", path.display());
    println!("public key: {}", public_path(&path).display());
    println!("{public}");
    Ok(true)
}

#[derive(Clone, Copy)]
enum PauseAction {
    Pause,
    Resume,
}

impl PauseAction {
    fn done(self, name: &str) {
        match self {
            PauseAction::Pause => println!("paused {name}"),
            PauseAction::Resume => println!("resumed {name}"),
        }
    }
}

fn pause_resume(action: PauseAction, name: &str) -> Result<bool> {
    let vm = VmPaths::discover(name)?;
    if !vm.is_running() {
        anyhow::bail!("{name} is not running");
    }
    if let Ok(mut client) = daemon_ping(&vm) {
        let result = match action {
            PauseAction::Pause => client.pause(),
            PauseAction::Resume => client.resume(),
        };
        result?;
        action.done(name);
        return Ok(true);
    }
    let mut qmp = connect_unix(&vm.qmp_socket)
        .with_context(|| format!("connect to {}", vm.qmp_socket.display()))?;
    qmp.handshake()?;
    let result = match action {
        PauseAction::Pause => qmp.pause(),
        PauseAction::Resume => qmp.resume(),
    };
    result?;
    action.done(name);
    Ok(true)
}

#[cfg(test)]
mod update_url_tests {
    use super::fetch_update;

    #[test]
    fn plaintext_update_urls_are_refused() {
        assert!(fetch_update("http://example.invalid/macxvm").is_err());
        assert!(fetch_update("ftp://example.invalid/macxvm").is_err());
    }
}
