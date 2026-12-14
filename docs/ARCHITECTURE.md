<div align="center">

# Architecture - MacXVM

[![Version](https://img.shields.io/badge/version-1.2.5-2563eb?style=flat-square&logo=semver)](../CHANGELOG.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-dc2626?style=flat-square)](../LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-16a34a?style=flat-square&logo=rust)
![Platform](https://img.shields.io/badge/platform-Linux-9333ea?style=flat-square&logo=linux)

</div>

---

## Language

<a href="ARCHITECTURE.md">🇬🇧 English</a> · <a href="ARCHITECTURE_AR.md">🇸🇦 العربية</a>

---

MacXVM is a native Linux user-space product. It does not virtualize the Linux
desktop, wrap a browser, or link a GPL backend into the Apache-2.0 host.

## Processes

```
GTK4 manager / desktop / app windows (macxvm-ui, macxvm-cli)
        │ control socket (JSON)        │ frame socket (RGBA header + pixels)
macxvm-daemon (per VM, one per running guest)
        │ QMP · VNC · SSH
QEMU + reims-vgpu (pinned, built at setup)
        │ Vulkan / NVDEC
NVIDIA GPU
```

- `macxvm-daemon` is the **single owner** of the VM's QMP, VNC and SSH
  connections. A desktop, app-window host, idle supervisor, pause command or
  benchmark all go through its control socket. QEMU therefore never sees two
  QMP clients, and host sleep recovery is a reconnect inside the daemon.
- The broker publishes VNC frames, with a QMP `screendump` fallback when the
  pinned VNC server accepts a client but does not deliver a whole framebuffer.
- The **frame socket** carries only binary frames: a 16-byte magic/width/
  height/length header followed by RGBA pixels. Frames never cross D-Bus or the
  JSON control channel. Each subscriber has a one-frame channel; a slow client
  drops frames instead of blocking the VNC reader.
- The **control socket** is newline-delimited JSON. It carries status, pause,
  resume, powerdown, quit, input, windows, apps, clipboard, launch, audio,
  installer, latency and shutdown. It never carries pixels.
- The same control surface is exported on the session bus as
  `org.macxvm.Daemon` at `/org/macxvm/Daemon` (methods `Ping`, `Status`,
  `Pause`, `Resume`, `PowerDown`, `Shutdown`, `Latency`, `Windows`, `Apps`,
  `Audio`, `Installer`, `ClipboardGet`, `ClipboardSet`, `Launch`, `Input`).
  D-Bus is control-only; frames remain on the binary socket.
- The UI uses GTK4 for Wayland and X11. It crops each guest window from the
  full framebuffer, maps pointer events through the aspect-fit content area
  plus the guest origin, and translates GTK keyvals to evdev positions and
  QKeyCodes. The modifier policy can swap Ctrl and Super.
- The full-desktop window is the installer, Finder, System Settings, recovery
  and failure fallback.

## Backend

`macxvm backend build` clones the pinned reims-vgpu and metal2vulkan trees,
applies the patched-metal2vulkan `[patch]`, fetches `vendor/qemu` at the QEMU
pin, applies the three WSM Linux patches, and runs upstream's
`scripts/install-ctl.sh` with isolated `XDG_DATA_HOME`, `XDG_CACHE_HOME`,
`CARGO_INSTALL_ROOT` and `CARGO_TARGET_DIR`.

The result is published under `~/.local/share/macxvm/backend/<revision>/` with
`bin/reims-ctl`, `qemu/`, and `manifest.json`. `reims-ctl` is always run with
`REIMS_CTL_QEMU=<backend>/qemu/bin/qemu-system-x86_64`, so the pinned QEMU is
the one used. The VM directory and `vm.toml` remain reims-ctl's.

Pins and patch hashes live in `third_party/revisions.toml`,
`patches/SHA256SUMS` and the generated backend manifest. A patch that no longer
applies stops the build before anything is published.

## VM lifecycle

`reims-ctl` owns the VM definition and the QEMU process. MacXVM adds a headless
VNC socket with `reims-ctl set --env REIMS_VGPU_WINDOW=0 --extra-args "-vnc
unix:<vm>/vnc.sock"`. QMP stays at `<vm>/qmp.sock` (or the runtime-directory
fallback for long paths). The daemon's control and frame sockets use the same
rule.

`macxvm create` picks a free loopback SSH port and records it in `vm.toml`.
`macxvm provision` copies a generated Ed25519 key, enables Remote Login, grants
passwordless sudo, disables sleep, sets a light backdrop and installs the JXA
window reporter.

## Safety and bounds

- Every frame, rectangle, stride, JSON line, window count, clipboard payload,
  file body and install path is bounded before allocation.
- Window lists and app results are untrusted guest data. The host clamps
  coordinates to the framebuffer and drops malformed entries.
- SSH commands are argument vectors or explicitly quoted shell scripts; no host
  path is mounted into the guest for installation.
- WebDAV binds loopback only, requires a per-install token, and rejects path
  traversal and symlink escapes.
- Diagnostics redact serials, OSK, passwords, tokens, authorization headers
  and SSH keys.
- Self-update verifies an Ed25519 manifest, refuses a running VM or daemon, and
  replaces only the current executable; the VM disk is untouched.

## Failure model

- Guest reboot/QEMU exit: the VNC socket disappears; after five missing checks
  the daemon stops and host windows quit.
- Host sleep: VNC reconnects while the socket still exists; QMP reconnects on
  the next command and retries once.
- Crash: `macxvm recover` removes stale QMP/VNC/daemon sockets and pidfiles,
  while never touching a live QEMU.
- Slow UI: frames drop; input and control stay responsive.
- Missing device: camera and V4L2-only paths return an explicit error; the
  guest and VM are not touched.

## State

```
~/.local/share/reims-ctl/vms/<name>/   # reims-ctl owns it
~/.local/share/macxvm/backend/<rev>/   # pinned build + manifest
~/.local/share/macxvm/
  logs/ diagnostics/ acceptance/ soak/ apps/ icons/ share/
~/.config/macxvm/settings.json         # local preferences
```

The daemon is per user. There is no root daemon and no setuid helper.
