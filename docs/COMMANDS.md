<div align="center">

# Commands - MacXVM

[![Version](https://img.shields.io/badge/version-1.2.5-2563eb?style=flat-square&logo=semver)](../CHANGELOG.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-dc2626?style=flat-square)](../LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-16a34a?style=flat-square&logo=rust)
![Platform](https://img.shields.io/badge/platform-Linux-9333ea?style=flat-square&logo=linux)

</div>

---

## Language

<a href="COMMANDS.md">🇬🇧 English</a> · <a href="COMMANDS_AR.md">🇸🇦 العربية</a>

---

All commands accept `--backend PATH` to use a prebuilt backend tree instead of
`~/.local/share/macxvm/backend/current`.

## Host and backend

| Command | Purpose |
|---|---|
| `macxvm doctor [--json]` | Kernel, KVM, udmabuf, map count, Vulkan/NVIDIA, kvm group, session, disk, reims-ctl, backend and build dependencies. |
| `macxvm setup [--name mac]` | Host check → backend → VM → installer → provisioning; prints the next step. |
| `macxvm backend build --yes [--force] [--source DIR] [--skip-qemu] [--dry-run]` | Clone, patch, build and publish the pinned backend. |
| `macxvm backend verify` | Manifest hashes, reims-ctl doctor/gpus, QEMU device and Vulkan. |
| `macxvm backend adopt PATH` | Write the manifest for a locally built backend and point `current` at it. |
| `macxvm backend notices` | GPL/LGPL obligations for the pins. |
| `macxvm devices NAME` | Active GPU, display, audio, network, USB and disk settings. |

```sh
macxvm doctor
macxvm backend build --yes
macxvm backend verify
```

## VM lifecycle

| Command | Purpose |
|---|---|
| `macxvm create NAME [--macos VERSION] [--cpus N] [--memory SIZE] [--disk-size SIZE] [--ssh-port PORT] [--gpu N] [--displays N] [--resolution WxH] [--audio] [--network] [--mac MAC] [--start] [--no-vnc]` | Create a VM and add the headless VNC socket. |
| `macxvm start NAME` | Start through reims-ctl. |
| `macxvm stop NAME [--force]` | Graceful stop through the daemon, or reims-ctl. |
| `macxvm status` | List the reims-ctl VMs. |
| `macxvm logs NAME [--serial] [--lines N]` | Tail the QEMU or serial log. |
| `macxvm recover NAME [--json]` | Remove stale QMP/VNC/daemon sockets and pidfiles after a crash. |

`create` chooses a free loopback SSH port unless `--ssh-port 0` disables it.

## Runtime

| Command | Purpose |
|---|---|
| `macxvm daemon start NAME [--ssh-user USER] [--key PATH]` | Start the per-VM broker. |
| `macxvm auto NAME [--ssh-user USER] [--guest-user USER] [--open]` | Wait for SSH, then provision, start the daemon, refresh the app library and optionally open app windows. |
| `macxvm daemon status NAME` | Query the broker. |
| `macxvm daemon stop NAME` | Stop the broker without stopping QEMU. |
| `macxvm desktop NAME [--ssh-user USER] [--key PATH]` | Full-desktop GTK window (installer/Finder/recovery). |
| `macxvm apps open NAME` | Rootless windows for every guest app window. |
| `macxvm apps list [--refresh]` | Cached app library; `--refresh` rescans. |
| `macxvm apps launch BUNDLE` | Launch by bundle ID and report a missing window. |
| `macxvm apps windows` | Guest window list. |
| `macxvm apps shortcut BUNDLE` | Write a `.desktop` shortcut and cached PNG icon. |
| `macxvm apps install FILE.dmg\|.pkg` | Copy the installer into the guest, then `hdiutil`/`installer`. |
| `macxvm provision NAME [--ssh-user USER] [--key PATH] [--guest-user USER] [--password PW] [--create-user] [--auto-login]` | Key, Remote Login, sudo, sleep, backdrop and JXA reporter. |
| `macxvm ssh-key [--path PATH]` | Create/print the MacXVM Ed25519 key. |
| `macxvm pause NAME` / `macxvm resume NAME` | QMP `stop`/`cont` through the broker. |
| `macxvm idle NAME [--pause-after S] [--stop-after S] [--interval S]` | Pause when no app window is open; installer/reporter failures count as activity. |

The daemon and desktop/app commands need the VM running. `desktop` and
`apps open` start the daemon on demand. The D-Bus control surface can be
inspected with `busctl --user introspect org.macxvm.Daemon /org/macxvm/Daemon`.

## Integration

| Command | Purpose |
|---|---|
| `macxvm clipboard get\|set\|watch\|sync` | Plain text (1 MiB) through `pbpaste`/`pbcopy`; `sync` uses `wl-clipboard` or `xclip` with loop suppression. |
| `macxvm share add PATH [--name NAME] [--readonly] [--port N]` | Opt a host directory into loopback WebDAV. |
| `macxvm share show` / `remove NAME` | Manage shares. |
| `macxvm share serve` | Serve every share on loopback and print the guest commands. |
| `macxvm share mount NAME` | Mount every share at `~/MacXVM/<name>` through `10.0.2.2`. |
| `macxvm share login NAME` | Install a guest LaunchAgent that mounts at login. |
| `macxvm camera list` / `attach NAME --device videoN` / `detach ...` | On-demand USB-backed V4L2 passthrough. |
| `macxvm audio status` | Guest output/input devices. |
| `macxvm audio gui` | Host PipeWire/PulseAudio default sink/source. |
| `macxvm settings show NAME` | Local preferences plus reims-ctl settings. |
| `macxvm settings set NAME ...` | Local preferences and reims-ctl resources/devices. |
| `macxvm settings gui` | GTK settings window. |
| `macxvm usb [NAME] [--add DEVICE] [--remove DEVICE]` | reims-ctl USB passthrough. |

Local settings include `--pause-idle`, `--idle-pause`, `--idle-stop`,
`--start-at-login` and `--modifier command|windows`. reims-ctl settings include
CPUs, memory, resolution, GPU, displays, audio, audio backend, disk controller,
network, MAC, SSH port, borderless, capture, logs, log level, stop timeout,
QEMU env and extra args. Audio and log flags apply to the running VM; they are
not stored as local preferences.

## Operations

| Command | Purpose |
|---|---|
| `macxvm bench NAME [--seconds N] [--json]` | Frame rate and input-to-frame latency through the daemon. |
| `macxvm soak NAME [--minutes N] [--json]` | Stability report under `~/.local/share/macxvm/soak/`. |
| `macxvm accept NAME [--perf-seconds N] [--soak-minutes N] [--app BUNDLE] [--json]` | Hardware acceptance checks and JSON report. |
| `macxvm diagnose [--name NAME] [--ssh-user USER] [--key PATH] [--output DIR] [--json]` | Redacted diagnostics archive. |
| `macxvm update check MANIFEST --public-key KEY` | Verify a signed update manifest. |
| `macxvm update apply MANIFEST --public-key KEY --yes` | Verify, download, hash-check and replace the executable; refuses a running VM/daemon. |

## Examples

```sh
macxvm create mac --macos tahoe --start
macxvm desktop mac
macxvm provision mac
macxvm apps open mac
macxvm bench mac --seconds 10
macxvm accept mac --perf-seconds 10 --json
macxvm share add ~/Documents --name docs --readonly
macxvm share serve
macxvm share mount mac
macxvm diagnose --name mac
```

`macxvm apps --name mac open` is the option-before-subcommand form used by the
manager and `.desktop` entries.
