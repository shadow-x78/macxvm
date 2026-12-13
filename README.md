<div align="center">

<a href="https://github.com/shadow-x78/macxvm">
  <img src="https://raw.githubusercontent.com/shadow-x78/macxvm/main/assets/logo/macxvm-banner.png" alt="MacXVM banner" width="100%" />
</a>

# MacXVM

macOS apps, native on Linux.

[![Version](https://img.shields.io/badge/version-1.1.1-007AFF?style=for-the-badge&logo=semver)](CHANGELOG.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-1D1D1F?style=for-the-badge)](LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-76B900?style=for-the-badge&logo=rust)
![Platform](https://img.shields.io/badge/platform-Linux%20x86__64-5E5CE6?style=for-the-badge&logo=linux)

</div>

---

## Language

<a href="README.md">🇬🇧 English</a> · <a href="README_AR.md">🇸🇦 العربية</a>

**Documentation:** [docs/README.md](docs/README.md) · **Changelog:** [CHANGELOG.md](CHANGELOG.md)

---

## Table of Contents

- [Overview](#overview)
- [Comparison](#comparison)
- [Use cases](#use-cases)
- [Features](#features)
- [Requirements](#requirements)
- [Installation](#installation)
- [Usage](#usage)
- [Architecture](#architecture)
- [Project structure](#project-structure)
- [Packages](#packages)
- [State](#state)
- [Acceptance and performance](#acceptance-and-performance)
- [FAQ](#faq)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)
- [Legacy](#legacy)

---

<a id="overview"></a>
## Overview

MacXVM runs individual macOS applications as native Linux windows. A pinned
[reims-vgpu](https://github.com/steelbrain/reims-vgpu) guest provides Metal
through Vulkan on an NVIDIA GPU; a per-VM daemon owns QMP, VNC and SSH; a GTK4
window host presents application windows and the full desktop.

Nothing of Apple's is bundled. You provide the macOS installer asset and comply
with Apple's terms.

<a id="comparison"></a>
## Comparison

| Capability | Quickemu | OSX-KVM | UTM | **MacXVM** |
| :--- | :---: | :---: | :---: | :---: |
| Linux host | ✅ | ✅ | ❌ | ✅ |
| Full macOS desktop | ✅ | ✅ | ✅ | ✅ |
| One Linux window per macOS app | ❌ | ❌ | ❌ | ✅ |
| Metal applications through Vulkan on NVIDIA | ❌ | ⚠️ passthrough | ❌ | ✅ |
| Two-way clipboard | ⚠️ manual | ⚠️ manual | ✅ | ✅ |
| Host folders as guest shares | ✅ 9p/virtiofs | ✅ virtiofs | ✅ | ✅ WebDAV |
| Idle pause/resume and crash recovery | ❌ | ❌ | ⚠️ | ✅ |
| Signed self-update | ❌ | ❌ | ✅ | ✅ |

Comparisons are limited to the capabilities MacXVM targets. The other projects
are excellent general-purpose VM launchers; MacXVM is specifically a per-app
desktop integration for NVIDIA hosts.

<a id="use-cases"></a>
## Use cases

- Run Safari, Xcode, the iOS Simulator and design tools beside Linux apps.
- Build and test macOS projects on the same desk as the Linux toolchain.
- Keep macOS confined to a VM while using its apps like native windows.
- Share a folder or the clipboard between Linux and macOS without RDP stacks.
- Reproduce a macOS desktop, installer and recovery flow in one GTK window.

<a id="features"></a>
## Features

- **Rootless app windows** — one GTK window per macOS window, cropped from the
  guest framebuffer with pointer and keyboard input mapped back.
- **Full desktop** — one window for Setup Assistant, Finder, System Settings and
  Recovery.
- **App library** — cached bundle scan, built-in/user classification, launch by
  bundle ID, icons, `.desktop` shortcuts and `.dmg`/`.pkg` install by copy.
- **Integration** — two-way clipboard, opt-in loopback WebDAV shares mounted at
  `~/MacXVM`, PipeWire audio selection, USB-backed V4L2 camera passthrough.
- **Operations** — daemon-owned QMP/VNC/SSH, idle pause/resume, signed updates,
  redacted diagnostics, bench/soak reports and stale-socket recovery.
- **NVIDIA path** — Vulkan 1.3, `/dev/udmabuf`, `vm.max_map_count` and pinned
  reims-vgpu, QEMU and metal2vulkan builds with locked patches.
- **Branding** — `MacXVM` process name, window icon, desktop entry and a full
  hicolor icon ladder produced from the supplied design assets.

<a id="requirements"></a>
## Requirements

- Linux x86_64 with KVM, `/dev/kvm`, `/dev/udmabuf`, and kernel 7.2 or newer.
- An NVIDIA GPU with a working Vulkan 1.3 driver; no CPU fallback is claimed.
- `vm.max_map_count` at least 1048576 for the reims-vgpu runtime.
- GTK4, CMake, Ninja, pkg-config, a C toolchain, and the reims-vgpu build
  dependencies (`glib`, `pixman`, `libslirp`, `libusb`, `spice`, `gnutls`,
  Vulkan tools).
- Network access to the pinned reims-vgpu, QEMU and metal2vulkan revisions for
  the first backend build.
- A macOS installer asset you are entitled to use.

`macxvm doctor` reports the exact failures before any VM is created.

<a id="installation"></a>
## Installation

### Packages

Download the RPM or DEB from [Releases](https://github.com/shadow-x78/macxvm/releases):

```sh
sudo dnf install ./macxvm-1.1.1-1.x86_64.rpm
sudo apt install ./macxvm_1.1.1_amd64.deb
```

The package installs the binaries, desktop entry, icons, licenses and native
documents. The GPU backend is not bundled; it is built from pinned source at
setup.

### From source

```sh
git clone https://github.com/shadow-x78/macxvm
cd macxvm
cargo build --release --workspace
make install
```

or run the binaries from `target/release`. Then build the pinned backend:

```sh
macxvm doctor
macxvm backend build --yes
macxvm backend verify
```

<a id="usage"></a>
## Usage

```sh
macxvm create mac --macos tahoe --start   # create and boot the VM
macxvm desktop mac                        # complete the macOS installer
macxvm provision mac                      # SSH key, Remote Login, sudo, reporter
macxvm apps list --refresh                # scan the guest app library
macxvm apps open mac                      # rootless windows
macxvm daemon start mac                   # broker used by desktop/apps/idle
macxvm stop mac                           # graceful shutdown
```

`macxvm setup` walks host → backend → VM → installer → provisioning and prints
the next step. `macxvm auto mac --open` waits for SSH, provisions, starts the
daemon, refreshes the app library and opens the windows.

Common areas:

| Area | Commands |
|---|---|
| Host/backend | `doctor`, `setup`, `backend build\|verify\|notices`, `devices` |
| VM | `create`, `start`, `stop`, `status`, `logs`, `recover` |
| Runtime | `daemon start\|stop\|status`, `desktop`, `apps open\|list\|launch\|windows\|shortcut\|install` |
| Integration | `clipboard get\|set\|watch\|sync`, `share add\|remove\|show\|serve\|mount\|login`, `camera list\|attach\|detach`, `audio status\|gui` |
| Preferences | `settings show\|set\|gui`, `usb` |
| Operations | `idle`, `bench`, `soak`, `accept`, `diagnose`, `update check\|apply` |

Full reference: [docs/COMMANDS.md](docs/COMMANDS.md).

<a id="architecture"></a>
## Architecture

```
GTK4 manager / desktop / app windows (macxvm-ui, macxvm-cli)
        │ control socket (JSON)        │ frame socket (RGBA header + pixels)
macxvm-daemon (per VM, one per running guest)
        │ QMP · VNC · SSH
QEMU + reims-vgpu (pinned, built at setup)
        │ Vulkan / NVDEC
NVIDIA GPU
```

A per-VM `macxvm-daemon` is the only QMP/VNC/SSH client. It exposes a JSON
control socket, a binary RGBA frame socket and the `org.macxvm.Daemon` session
bus; the GTK window host reads frames and sends input without opening QEMU's
sockets. The VM definition stays with `reims-ctl`; the pinned backend is built
into the user's data directory.

Details: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) · [العربية](docs/ARCHITECTURE_AR.md).

<a id="project-structure"></a>
## Project structure

```
crates/
  macxvm-backend/   paths, pins, manifest, patches, reims-ctl wrapper, settings
  macxvm-cli/       command tree, doctor, diagnostics, idle policy, bench
  macxvm-daemon/    per-VM broker, control/frame protocol, D-Bus surface
  macxvm-guest/     SSH, app library, clipboard, audio, installer, Metal probe
  macxvm-input/     keyval/evdev/QKeyCode and pointer vocabulary
  macxvm-qmp/       QMP client and input event builders
  macxvm-share/     loopback WebDAV server and guest mount scripts
  macxvm-ui/        GTK4 manager, desktop, app windows, settings, audio
  macxvm-vnc/       RFB client and framebuffer
  macxvm-window/    window descriptors and geometry
  macxvm-xtask/     build, package, source and backend tasks
assets/logo/        banner, Arabic banner, mark, social preview
data/               desktop entries, icons, RPM spec
debian/             DEB control and maintainer scripts
docs/               architecture, commands, migration, native, release, support
patches/            hash-locked upstream patches
third_party/        pinned revisions
```

<a id="packages"></a>
## Packages

```sh
cargo xtask package --format rpm
cargo xtask package --format deb
cargo xtask package --format all
cargo xtask source
```

Artifacts land in `target/package/`.

<a id="state"></a>
## State

```
~/.local/share/reims-ctl/vms/<name>/   # reims-ctl VM directory
~/.local/share/macxvm/backend/<rev>/   # pinned backend + manifest
~/.local/share/macxvm/
  logs/ diagnostics/ acceptance/ soak/ apps/ icons/ share/
~/.config/macxvm/settings.json         # local preferences
```

No Apple credentials and no VM definition live in MacXVM state.

<a id="acceptance-and-performance"></a>
## Acceptance and performance

The hardware gate requires the reference NVIDIA host, a built backend and a
macOS 26.4+ guest. It covers install/boot/reboot, Metal, Safari, Xcode, the iOS
Simulator, streaming (≥55 fps, ≤50 ms input-to-frame), clipboard, shares, audio,
pause/resume, host reboot, Wayland GNOME/KDE, X11, NVDEC and a four-hour soak.

`macxvm accept` runs the Metal triangle, Xcode/Simulator probe and a read-write
WebDAV roundtrip; the Metal HUD screenshot and visual checks remain manual.
See [docs/NATIVE.md](docs/NATIVE.md).

<a id="faq"></a>
## FAQ

**Does MacXVM ship macOS?**
No. It ships no Apple software, firmware, boot loader, installer or keys. You
provide the installer asset and comply with Apple's terms.

**Which GPUs are supported?**
The runtime targets NVIDIA GPUs with Vulkan 1.3 and `/dev/udmabuf`. There is no
CPU rendering fallback.

**Wayland or X11?**
Both. The GTK4 windows are native on Wayland and X11; the guest display is
framebuffer-based and does not depend on the host compositor.

**Why a daemon?**
QEMU serves one QMP client. The daemon serialises QMP, VNC and SSH so the
desktop, app windows, idle supervisor, pause command and benchmarks never fight
over the sockets.

**Where are the backend sources?**
reims-vgpu, QEMU and metal2vulkan are cloned and built from pinned revisions at
`macxvm backend build`; they are not bundled into the Apache-2.0 host binary.
`macxvm backend notices` prints the GPL/LGPL obligations.

**Can I use an existing AMD/VFIO VM?**
No. The archived Go/AMD-VFIO implementation is at tag `legacy-go-final`; its VM
disks are not convertible to the reims-vgpu runtime.

<a id="documentation"></a>
## Documentation

| Document | English | العربية |
| --- | --- | --- |
| Index | [docs/README.md](docs/README.md) | [docs/README_AR.md](docs/README_AR.md) |
| Architecture | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | [docs/ARCHITECTURE_AR.md](docs/ARCHITECTURE_AR.md) |
| Commands | [docs/COMMANDS.md](docs/COMMANDS.md) | [docs/COMMANDS_AR.md](docs/COMMANDS_AR.md) |
| Migration | [docs/MIGRATION.md](docs/MIGRATION.md) | [docs/MIGRATION_AR.md](docs/MIGRATION_AR.md) |
| Native runtime | [docs/NATIVE.md](docs/NATIVE.md) | [docs/NATIVE_AR.md](docs/NATIVE_AR.md) |
| Release process | [docs/RELEASE.md](docs/RELEASE.md) | [docs/RELEASE_AR.md](docs/RELEASE_AR.md) |
| Troubleshooting | [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) | [docs/TROUBLESHOOTING_AR.md](docs/TROUBLESHOOTING_AR.md) |

<a id="contributing"></a>
## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md). Before a pull request:

```sh
make check
```

This runs formatting, clippy with warnings denied, the workspace tests, the
patch hash lock and the backend dry-run. Commits follow the release style used
by this repository:

```
macxvm | v1.1.1 | fix: keep the VNC socket owner-only
```

Security reports: [SECURITY.md](SECURITY.md).

<a id="license"></a>
## License

The host application is Apache-2.0 (see [LICENSE](LICENSE) and
[NOTICE](NOTICE)). reims-vgpu, QEMU and metal2vulkan are separate GPL/LGPL
programs built from pinned source and are not linked into, or shipped with, the
Apache-2.0 host binary. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and
`macxvm backend notices`.

The window reporter derives from WSM's Apache-2.0 guest code; attribution is
kept in [NOTICE](NOTICE) and in the JXA reporter.

Apple, macOS, Metal, Xcode and the Simulator are trademarks of Apple Inc.
MacXVM is independent and not endorsed by Apple.

<a id="legacy"></a>
## Legacy

The Go/AMD-VFIO product is archived at tag `legacy-go-final`. Its sources,
docs, changelog, security policy and contributing guide are recoverable from
that tag; documentation copies live in [docs/legacy-go/](docs/legacy-go/).
