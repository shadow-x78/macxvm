<div align="center">

# Native Runtime - MacXVM

[![Version](https://img.shields.io/badge/version-1.2.5-2563eb?style=flat-square&logo=semver)](../CHANGELOG.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-dc2626?style=flat-square)](../LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-16a34a?style=flat-square&logo=rust)
![Platform](https://img.shields.io/badge/platform-Linux-9333ea?style=flat-square&logo=linux)

</div>

---

## Language

<a href="NATIVE.md">🇬🇧 English</a> · <a href="NATIVE_AR.md">🇸🇦 العربية</a>

---

Status: 1.2.5 software release; the product docs and CI are native. The
hardware acceptance report on the reference NVIDIA host is the hardware-support
gate.

This is the native Linux product. It is not a web wrapper.

## Architecture

```
GTK4 desktop window (macxvm-ui)
        │ RFB frames in · QMP input out
QEMU + reims-vgpu (pinned, built by setup) ── SSH 127.0.0.1 ── macOS 26 guest
        │ Vulkan / NVDEC
NVIDIA GPU

The VNC/QMP/SSH sockets are behind `macxvm-daemon`, the single QMP/VNC/SSH
owner. The desktop and app-window hosts read frames from its frame socket and
send input over its control socket; the daemon serves the control protocol in
`macxvm_daemon::protocol`. The D-Bus surface exposes the same control
operations without changing the ownership model.
```

Rules:

- The daemon is per user. There is no root daemon and no setuid helper.
- `reims-ctl` owns the VM directory and the VM definition. MacXVM never edits
  `vm.toml` by hand.
- VNC and QMP listen on Unix sockets under the VM directory, never TCP.
- SSH is forwarded to a random loopback port.
- Frames and window lists are untrusted guest data: every length, rectangle,
  stride, and payload is bounded before allocation.
- The window host consumes frames in-process; pixels never cross D-Bus.

## State

```
~/.local/share/reims-ctl/vms/<name>/     # owned by reims-ctl
~/.local/share/macxvm/
  backend/<revision>/                    # built backend + manifest.json
  backend/src/                           # pinned build checkouts
  backend/staging/                       # isolated upstream build tree
  ui.json                                # app registry, settings, shortcuts
  logs/
  diagnostics/
  share/
~/.config/macxvm/                        # user-visible settings
```

No Apple credentials and no VM definition live in MacXVM state. Serial numbers
and SSH keys are redacted from diagnostics.

## What exists now

- Cargo workspace with the crates from the plan: CLI, daemon, backend, QMP,
  VNC, window, input, guest, share, UI, xtask.
- `macxvm doctor`: kernel >= 7.2, `/dev/kvm`, `/dev/udmabuf`,
  `vm.max_map_count`, Vulkan 1.3 with an NVIDIA device, `nvidia-smi`, the kvm
  group, Wayland/X11, free disk, `reims-ctl`, and the built backend.
- Pinned backend build plan: reims-vgpu `3731afd9...`, QEMU `4571bc5...`,
  metal2vulkan `0b0ac58...`, with seven patches. Every patch is checked with
  `git apply --check` and its SHA-256 is written to the backend manifest.
- QMP client with bounded JSON, input event builders, handshake, and
  `stop`/`cont` for pause/resume. QEMU serves one QMP client at a time; the
  per-VM daemon is that owner, and every command goes through it.
- RFB client with bounded handshake, framebuffer, raw/copy-rect/desktop-size
  encodings, and BGRX-to-RGBA conversion.
- evdev-to-QKeyCode table, modifier policy, guest window JSON parser, JXA
  reporter, shell quoting, app discovery, WebDAV share with token auth.
- `macxvm create|start|stop|status|logs|pause|resume`: reims-ctl owns the VM;
  `create` adds `REIMS_VGPU_WINDOW=0` and a headless `-vnc unix:` socket through
  `reims-ctl set`, so the guest has no host-side QEMU window.
- `macxvm desktop NAME`: a GTK4 full-desktop window. VNC frames are copied
  into a `GdkMemoryTexture`; keyboard, pointer, buttons and wheel go back over
  QMP. The window maps GTK keyvals to evdev positions, then to QKeyCodes.
- `macxvm clipboard get|set|watch|sync`: plain text through `pbpaste`/`pbcopy`,
  capped at 1 MiB. `sync` uses `wl-clipboard` or `xclip` and a loop-suppressing
  change detector; a missing host clipboard never erases the guest.
- `macxvm idle NAME`: pause the vCPUs through QMP after `--pause-after` with no
  app window, resume when one appears, and ask the guest to power down after
  `--stop-after`. A failed window reporter or a running Setup Assistant is
  treated as activity, never as idle.
- `macxvm camera list|attach|detach`: lists V4L2 nodes and passes a
  USB-backed camera through reims-ctl only on request. A V4L2-only virtual
  camera is refused with the reason; there is no permanent automatic grant.
- `macxvm audio status`: probes `system_profiler SPAudioDataType` for output and
  input devices, so the reims-ctl PipeWire backend can be verified.
- `macxvm audio gui`: selects the host PipeWire/PulseAudio default sink and
  source through `pactl`; the guest uses reims-ctl's PipeWire backend.
- `macxvm devices NAME`: shows the active GPU, display, audio, network, USB
  and disk settings from reims-ctl.
- `macxvm create` and `settings set` expose GPU selection, display count and
  resolution, NVMe/AHCI/virtio disk controller, audio/backend, user-mode
  network and MAC, borderless/capture/logs, stop timeout and QEMU env.
- `macxvm settings show|set` and `macxvm usb`: reims-ctl stays the owner of
  vCPUs, memory, audio (including the PipeWire backend), user-mode network,
  SSH forwarding, GPU/displays and USB passthrough. Settings apply at the next
  start.
- `macxvm share add|remove|show|serve`: opt-in loopback WebDAV roots.
- `macxvm apps launch`: waits up to 3 seconds for a window and reports a
  menu-bar-only or still-starting app when none appears.
- `macxvm apps list [--refresh]`: a cached (1 hour) scan of
  `/Applications` and `/System/Applications`, marking system and user apps.
- `macxvm apps shortcut BUNDLE`: writes a `.desktop` file with a cached PNG
  icon fetched through `sips`/`qlmanage`.
- `macxvm apps install FILE.dmg|.pkg`: copies the installer into the guest
  with `scp`, then uses `hdiutil`/`installer` there; host paths are never
  mounted.
- `macxvm apps list|launch|windows|open`: the application library over one SSH
  round trip, `open -b` launch, the JXA window list, and rootless windows: one
  GTK window per guest application window, cropped from the full framebuffer,
  with pointer events offset by the guest origin. Closing a host window hides
  it; the guest app and VM stay up. The full desktop remains available.
- `macxvm setup`: host check -> backend -> VM -> installer -> provisioning,
  backed by the CLI's `SetupState` machine.
- `macxvm provision` and `macxvm ssh-key`: generate an Ed25519 key, install it
  in the guest, enable Remote Login, passwordless sudo, auto-login, sleep off,
  a light static backdrop, and the JXA window reporter. It is idempotent and never stores the guest
  password.
- Idle policy with tests; the CLI's `Supervisor` wires pause/resume/stop to
  whichever client owns the VM (daemon control socket or QMP).
- `macxvm-ui` manager window with VM state and start/desktop/apps/settings/stop
  actions; installed as the desktop entry.

## Build and check

```sh
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p macxvm-cli -- doctor
cargo run -p macxvm-cli -- doctor --json
cargo run -p macxvm-cli -- backend build --dry-run
```

`--backend PATH` (global) points the CLI at a prebuilt backend tree instead of
`~/.local/share/macxvm/backend/current`.

## Backend build

```sh
macxvm backend build --yes
macxvm backend verify
macxvm backend notices
```

The build clones the pinned reims-vgpu and metal2vulkan trees, applies the
patched metal2vulkan to reims-vgpu through a Cargo `[patch]`, fetches
`vendor/qemu` at the pinned commit, applies the three WSM Linux patches, then
runs reims-vgpu's `scripts/install-ctl.sh` with an isolated `XDG_DATA_HOME`,
`XDG_CACHE_HOME`, `CARGO_INSTALL_ROOT`, and `CARGO_TARGET_DIR`. The resulting
`reims-ctl`, its QEMU, and the manifest are published under
`~/.local/share/macxvm/backend/<revision>/`.

The build needs the reims-vgpu package list (glib, pixman, libslirp, libusb,
SPICE, gnutls, Vulkan tools, meson/ninja, and so on), the rust toolchain that
reims-vgpu pins, and network access to the pinned repositories. On this
reference host the first build could not run unattended because
`libslirp-devel`, `libusb1-devel`, `spice-server-devel`, and `meson` are
missing and `sudo` requires a password. `macxvm backend build --yes` tells the
upstream installer to install them; run it from a terminal that can elevate,
or install the packages first.

## Full desktop

```sh
macxvm create mac --macos tahoe --start
macxvm desktop mac
```

`create` forwards SSH on a free loopback port and prints it. `desktop` needs
the VNC socket from `create`; a VM made by bare reims-ctl has none until its
extra args include the socket. The window is one full-desktop surface;
per-app windows are opened separately with `macxvm apps open`.

The desktop reads frames and sends input through the per-VM daemon; it never
opens QMP itself, so `macxvm pause`, `resume` and `stop` work while it is open.

`pause` and `resume` use QMP `stop`/`cont`. `stop` asks reims-ctl for the
graceful guest shutdown. `logs` tails `logs/qemu.log` or `--serial`.

`macxvm daemon start|status|stop NAME` starts or stops the per-VM broker. The
desktop and app-window commands start it automatically. Control and frame
sockets live beside the VM (`daemon-control.sock`, `daemon-frames.sock`) with
the runtime-directory fallback for long paths.

`macxvm share add PATH [--name NAME] [--readonly] [--port N]` opts a host
directory in; `share serve` binds each entry on loopback at its stable port;
`share mount VM` mounts each at `~/MacXVM/<name>` in Finder; `share login VM`
installs a LaunchAgent that mounts them at login while `share serve` runs. The guest reaches
it through QEMU user-mode NAT at `10.0.2.2`; the token is the Basic-auth
password. No SMB, no network-wide bind.

`macxvm apps open` runs the rootless window host. It needs SSH provisioning and
a display. The host window carries the guest window title; the guest's own
title bar is part of the cropped frame, so a host decoration appears above it.
Wayland does not let a client place its own windows: the compositor decides
where each app window opens.

## Provisioning

```sh
macxvm ssh-key                    # create/print the Ed25519 key
macxvm provision mac --ssh-user macxvm
```

The guest must have Remote Login on and the public key in the SSH user's
`authorized_keys` for the first connection. `provision --create-user
--password ...` also creates the guest user; the password is passed to
`sysadminctl` over SSH and is not written to MacXVM state.

## Doctor behavior

- A kernel older than 7.2 is a required failure with the detected release.
- Missing or unopenable `/dev/kvm` or `/dev/udmabuf` is a required failure.
  Missing udmabuf access fails before any VM is created.
- A low `vm.max_map_count` is a warning with the measured value and the sysctl
  command.
- Vulkan must be 1.3+ and expose an NVIDIA device. llvmpipe alone is a failure:
  there is no CPU fallback claim.
- `nvidia-smi` must answer. A driver/library mismatch is reported as the
  failure it is.
- A missing `reims-ctl` or backend is a warning: the next step is
  `macxvm backend build`.
- A missing Wayland/X11 session is a required failure.

## Runtime status

Implemented: app discovery/launch/window listing with an hourly cache, built-in
and user classification, icon and `.desktop` shortcuts, `.dmg`/`.pkg` install
by copy; rootless per-app GTK windows; loop-suppressed clipboard sync; opt-in
WebDAV shares with stable ports, guest mount and login agent; reims-ctl
settings/USB/audio/network delegation; an audio device GUI and probe; the
daemon-owned QMP/VNC/SSH broker; and on-demand USB-backed camera passthrough.

When the VNC stream ends (guest reboot or QEMU exit), the desktop and app
window hosts quit instead of leaving stale frames. A missing QMP/VNC socket
cleans up the daemon's sockets and pidfile; a dead frame subscriber is dropped;
a closed control or frame client returns an error. The broker integration test
covers control, a frame, and shutdown with mock QMP/VNC sockets.

Host sleep is handled by reconnecting: the VNC stream retries while its socket
still exists, and five missing socket checks stop the broker and close host
windows. A failed QMP command triggers a reconnect and one retry on the next
command. The daemon never needs to be restarted for a resumed guest.

`macxvm idle` uses the daemon control socket when the broker is running, so it
can pause and resume alongside the desktop or app windows. Without a broker it
falls back to the direct QMP socket.

`macxvm settings show|set|gui` persists MacXVM preferences in
`~/.config/macxvm/settings.json`: pause-on-idle and its deadlines, start at
login (an XDG autostart entry), Super/Ctrl-to-Command, reduce motion, audio and
logging. VM CPU, memory, GPU, disk, network and audio-backend values still go
through reims-ctl. `macxvm idle` uses the stored idle deadlines and refuses to
run when pause-on-idle is off.

`macxvm diagnose --name NAME` writes a redacted archive: host checks, backend
manifest, reims-ctl doctor/gpus/list, Vulkan/NVIDIA, VM paths, QEMU log tail,
daemon status, guest windows and settings. Serial numbers, OSK, passwords,
tokens, authorization headers, SSH keys and private-key lines are replaced by
`[redacted]`. The archive carries a SHA-256 file manifest.

`macxvm accept NAME` runs the hardware checks that can be automated: backend
verification, VM state, app library and launch, clipboard round trip, guest
audio devices and Metal support. It writes `acceptance/<vm>-<time>.json` and
exits non-zero on a failed check. The Finder share and Metal triangle remain
manual checks; a host-sleep suspend/resume test is hardware-only.

Crash recovery: `macxvm recover NAME` removes stale QMP/VNC/daemon sockets and
pidfiles when QEMU is gone, keeps a live daemon's sockets, and never touches a
running QEMU. `macxvm daemon start` also recreates its own sockets.

Self-update: `macxvm update check --manifest FILE --public-key FILE` verifies an
Ed25519 manifest signed over version, URL and artifact SHA-256. `update apply
--yes` downloads the artifact, checks its hash, refuses while the VM or daemon
is running, and replaces only the current executable. The VM disk is never
touched.

Packaging: `cargo xtask package --format rpm|deb|all` builds
`macxvm-0.1.0-1.x86_64.rpm` or `macxvm_0.1.0_amd64.deb` with the four binaries,
desktop entry, icon, licenses and native docs. The virtual GPU backend is not
bundled; setup builds it from pinned source.

The hardware acceptance run is the release gate, not a code gap. Optional
StatusNotifierItem tray and the D-Bus transport swap for the broker remain
future work.

## Acceptance

```sh
macxvm accept mac --app com.apple.Safari
macxvm accept mac --json
```

The report is JSON: `pass`, `fail`, or `skip` per check. A missing backend or
guest is a failed check, not a silent pass. The Metal check compiles and runs an
offscreen triangle in the guest; Xcode requires an available simulator; a
read-write share is mounted, written from the guest and read on the host. The
Metal HUD screenshot and visual/audio checks remain manual.

`accept --perf-seconds N` measures frame rate and input-to-frame latency through
the daemon (`>= 55 fps`, `<= 50 ms` gates). `accept --soak-minutes N` writes a
stability report under `~/.local/share/macxvm/soak/`. `macxvm bench` and
`macxvm soak` run the same measurements standalone.

## Licensing

The host application is Apache-2.0. reims-vgpu, QEMU, and metal2vulkan are
separate GPL/LGPL programs built from pinned source at setup; they are never
linked into the host binary or shipped in its release archive. See `NOTICE`,
`THIRD_PARTY_NOTICES.md`, and `macxvm backend notices`.

Apple, macOS, and Metal are trademarks of Apple Inc. MacXVM is independent and
not endorsed by Apple.
