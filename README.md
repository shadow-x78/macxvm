<div align="center">

<a href="https://github.com/shadow-x78/macxvm">
  <img src="https://raw.githubusercontent.com/shadow-x78/macxvm/main/assets/logo/macxvm-banner.png" alt="MacXVM banner" width="100%" />
</a>

# MacXVM

macOS apps, native on Linux.

[![Version](https://img.shields.io/badge/version-1.2.5-007AFF?style=for-the-badge&logo=semver)](CHANGELOG.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-1D1D1F?style=for-the-badge)](LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-76B900?style=for-the-badge&logo=rust)
![Platform](https://img.shields.io/badge/platform-Linux%20x86__64-5E5CE6?style=for-the-badge&logo=linux)

</div>

---

## Language

<a href="README.md">🇬🇧 English</a> · <a href="README_AR.md">🇸🇦 العربية</a>

---

## Table of Contents

- [Overview](#overview)
- [Comparison](#comparison)
- [Use cases](#use-cases)
- [Features](#features)
- [Desktop support](#desktop-support)
- [Installation](#installation)
- [Usage](#usage)
- [Architecture](#architecture)
- [Project structure](#project-structure)
- [FAQ](#faq)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)

---

<a id="overview"></a>
## Overview

MacXVM runs individual macOS applications as native Linux windows. A pinned
[reims-vgpu](https://github.com/steelbrain/reims-vgpu) guest provides Metal
through Vulkan on an NVIDIA GPU; a per-VM daemon owns QMP, VNC and SSH; a GTK4
window host presents application windows and the full desktop. Nothing of
Apple's is bundled: you provide the macOS installer asset and comply with
Apple's terms.

It needs Linux x86_64 with KVM, `/dev/udmabuf`, kernel 7.2 or newer, an NVIDIA
GPU with Vulkan 1.3, and `vm.max_map_count` at least 1048576. `macxvm doctor`
reports every missing piece before a VM is created.

<a id="comparison"></a>
## Comparison

| Capability | Quickemu | OSX-KVM | UTM | **MacXVM** |
| :--- | :---: | :---: | :---: | :---: |
| Linux host | ✅ | ✅ | ❌ | ✅ |
| Full macOS desktop | ✅ | ✅ | ✅ | ✅ |
| One Linux window per macOS app | ❌ | ❌ | ❌ | ✅ |
| Metal applications through Vulkan on NVIDIA | ❌ | ⚠️ passthrough | ❌ | ✅ |
| Two-way clipboard | ⚠️ manual | ⚠️ manual | ✅ | ✅ |
| Host folders shared into the guest | ✅ 9p/virtiofs | ✅ virtiofs | ✅ | ✅ WebDAV |
| Idle pause/resume and crash recovery | ❌ | ❌ | ⚠️ | ✅ |
| Signed self-update | ❌ | ❌ | ✅ | ✅ |
| Open source host | ✅ | ✅ | ✅ | ✅ Apache-2.0 |

The comparison covers the capabilities MacXVM targets. The other projects are
excellent general-purpose VM launchers; MacXVM is a per-app desktop integration
for NVIDIA hosts.

<a id="use-cases"></a>
## Use cases

- Run Safari, Xcode, the iOS Simulator and design tools beside Linux apps.
- Build and test macOS projects on the same desk as the Linux toolchain.
- Keep macOS confined to a VM while using its apps like native windows.
- Share a folder or the clipboard between Linux and macOS without RDP stacks.
- Replay the macOS installer, desktop and recovery flow in one GTK window.

<a id="features"></a>
## Features

- Rootless app windows: one GTK4 window per macOS window, cropped from the guest
  framebuffer with pointer and keyboard input mapped back.
- Full desktop: one window for Setup Assistant, Finder, System Settings and
  Recovery.
- App library: cached bundle scan, built-in/user classification, launch by
  bundle ID, icons, `.desktop` shortcuts and `.dmg`/`.pkg` install by copy.
- Integration: two-way clipboard, opt-in loopback WebDAV shares at `~/MacXVM`,
  PipeWire audio selection and USB-backed V4L2 camera passthrough.
- Operations: daemon-owned QMP/VNC/SSH, idle pause/resume, signed updates,
  redacted diagnostics, bench/soak reports and stale-socket recovery.
- NVIDIA path: Vulkan 1.3, `/dev/udmabuf`, `vm.max_map_count` and pinned
  reims-vgpu, QEMU and metal2vulkan builds with hash-locked patches.
- Branding: `MacXVM` process name, window icon, desktop entry and a full hicolor
  icon ladder from the supplied design assets.
- Packaging: RPM, DEB and a `git archive` source tarball with per-file SHA-256
  checksums in every release.

<a id="desktop-support"></a>
## Desktop support

| Environment | Desktop window | App windows | Input |
|-------------|----------------|-------------|-------|
| GNOME (Wayland) | ✅ GTK4 | ✅ GTK4 | ✅ pointer, keyboard |
| KDE Plasma (Wayland) | ✅ GTK4 | ✅ GTK4 | ✅ pointer, keyboard |
| Sway / Hyprland / wlroots | ✅ GTK4 | ✅ GTK4 | ✅ pointer, keyboard |
| X11 (XFCE, MATE, LXQt, ...) | ✅ GTK4 | ✅ GTK4 | ✅ pointer, keyboard |
| Anything else with GTK4 | ✅ | ✅ | ✅ |

The guest display is rendered by reims-vgpu and streamed through the daemon, so
it does not depend on the host compositor. `macxvm doctor` prints the session
type, GPU, Vulkan version and every missing prerequisite.

<a id="installation"></a>
## Installation

**Fedora (COPR):**

```bash
sudo dnf copr enable shadow-x78/macxvm -y
sudo dnf install macxvm
```

**Fedora, RHEL, openSUSE (RPM):**

```bash
sudo dnf install ./macxvm_x86_64.rpm
```

**Ubuntu, Debian, Linux Mint (DEB):**

```bash
sudo apt install ./macxvm_amd64.deb
```

Download both from [GitHub Releases](https://github.com/shadow-x78/macxvm/releases).
The package installs the binaries, desktop entry, icons, licenses and native
documents; the GPU backend is not bundled.

Fedora COPR is live for Fedora 43, 44 and 45. The Ubuntu PPA source for noble
is uploaded to `ppa:shadow-x78/ppa`; the Launchpad build succeeded and the
package is awaiting publication. Packaging steps are in
[docs/PACKAGING.md](docs/PACKAGING.md).

**From source:**

```bash
git clone https://github.com/shadow-x78/macxvm.git ~/MacXVM
cd ~/MacXVM
cargo build --release --workspace
make install
```

Then build the pinned backend from source. It clones reims-vgpu, QEMU and
metal2vulkan at the locked revisions, applies the hash-locked patches and
publishes a per-user backend:

```bash
macxvm doctor
macxvm backend build --yes
macxvm backend verify
```

<a id="usage"></a>
## Usage

```bash
macxvm setup                              # host -> backend -> VM -> installer -> provision
macxvm create mac --macos tahoe --start   # or create and boot directly
macxvm desktop mac                        # run the macOS installer
macxvm provision mac                      # SSH key, Remote Login, sudo, JXA reporter
macxvm apps list --refresh                # scan the guest app library
macxvm apps open mac                      # rootless app windows
macxvm auto mac --open                    # wait for SSH, provision, daemon, windows
macxvm stop mac                           # graceful shutdown
```

`macxvm setup` prints the next step for a fresh host. `macxvm auto` is the
one-shot path once the guest is installed: it waits for SSH, provisions,
starts the per-VM daemon, refreshes the app library and opens the windows.
Every command is documented in [docs/COMMANDS.md](docs/COMMANDS.md).

<a id="architecture"></a>
## Architecture

```mermaid
graph TB
    subgraph host["MacXVM host (Apache-2.0)"]
        ui["GTK4 manager / desktop / app windows<br/>(macxvm-ui, macxvm-cli)"]
        daemon["macxvm-daemon<br/>(QMP · VNC · SSH · D-Bus)"]
        ui <-->|"control JSON · RGBA frames"| daemon
    end

    subgraph guest["macOS guest"]
        qemu["QEMU + reims-vgpu<br/>(pinned, built at setup)"]
    end

    daemon <-->|"QMP · VNC · SSH"| qemu
    qemu -->|"Vulkan / NVDEC"| gpu["NVIDIA GPU"]
```

The per-VM daemon is the only QMP/VNC/SSH client. It exposes a JSON control
socket, a binary RGBA frame socket and the `org.macxvm.Daemon` session bus; the
GTK windows read frames and send input without opening QEMU's sockets. The VM
definition stays with `reims-ctl`; the pinned backend lives in the user's data
directory. Details: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

<a id="project-structure"></a>
## Project structure

```
macxvm/
├── crates/
│   ├── macxvm-backend/      # paths, pins, manifest, patches, reims-ctl, settings
│   ├── macxvm-cli/          # commands, doctor, diagnostics, idle policy, bench
│   ├── macxvm-daemon/       # per-VM broker, control/frame protocol, D-Bus
│   ├── macxvm-guest/        # SSH, app library, clipboard, audio, installer
│   ├── macxvm-input/        # keyval/evdev/QKeyCode and pointer vocabulary
│   ├── macxvm-qmp/          # QMP client and input event builders
│   ├── macxvm-share/        # loopback WebDAV server and guest mount scripts
│   ├── macxvm-ui/           # GTK4 manager, desktop, app windows, settings
│   ├── macxvm-vnc/          # RFB client and framebuffer
│   ├── macxvm-window/       # window descriptors and geometry
│   └── macxvm-xtask/        # build, package, source and backend tasks
├── assets/
│   └── logo/                # banners, mark, app icon, social preview
├── data/                    # desktop entries, icons, RPM spec
├── debian/                  # DEB control and maintainer scripts
├── docs/                    # guides (English + Arabic)
├── patches/                 # hash-locked upstream patches
└── third_party/             # pinned revisions
```

<a id="faq"></a>
## FAQ

<details>
<summary><b>Does MacXVM ship macOS?</b></summary>
<br>
No. It ships no Apple software, firmware, boot loader, installer or keys. You
provide the installer asset and comply with Apple's terms.
</details>

<details>
<summary><b>Which GPUs are supported?</b></summary>
<br>
The runtime targets NVIDIA GPUs with Vulkan 1.3 and `/dev/udmabuf`. There is no
CPU rendering fallback; `macxvm doctor` reports a missing or mismatched driver
as a required failure.
</details>

<details>
<summary><b>Wayland or X11?</b></summary>
<br>
Both. The GTK4 windows are native on Wayland and X11; the guest display is
framebuffer-based and does not depend on the host compositor.
</details>

<details>
<summary><b>Why a daemon?</b></summary>
<br>
QEMU serves one QMP client. The daemon serialises QMP, VNC and SSH so the
desktop, app windows, idle supervisor, pause command and benchmarks never fight
over the sockets.
</details>

<details>
<summary><b>Where are the backend sources?</b></summary>
<br>
reims-vgpu, QEMU and metal2vulkan are cloned and built from pinned revisions at
`macxvm backend build`; they are not bundled into the Apache-2.0 host binary.
`macxvm backend notices` prints the GPL/LGPL obligations.
</details>

<a id="documentation"></a>
## Documentation

| Document | Description |
|----------|-------------|
| [ARCHITECTURE.md](docs/ARCHITECTURE.md) | Processes, sockets, backend pins, state and failure model · [العربية](docs/ARCHITECTURE_AR.md) |
| [COMMANDS.md](docs/COMMANDS.md) | Every command with examples · [العربية](docs/COMMANDS_AR.md) |
| [NATIVE.md](docs/NATIVE.md) | Runtime status, acceptance harness and limits · [العربية](docs/NATIVE_AR.md) |
| [RELEASE.md](docs/RELEASE.md) | Hardware gate, packages, update manifest and tagging · [العربية](docs/RELEASE_AR.md) |
| [PACKAGING.md](docs/PACKAGING.md) | Fedora COPR, Debian/Ubuntu and release package workflow · [العربية](docs/PACKAGING_AR.md) |
| [TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) | Host, GPU, VNC, QMP, share, update and recovery failures · [العربية](docs/TROUBLESHOOTING_AR.md) |

<a id="contributing"></a>
## Contributing

1. Fork the repository and create a branch (`feature/`, `fix/`, `docs/`, `chore/`).
2. Keep `make check` green: formatting, clippy with warnings denied, workspace
   tests, the patch hash lock and the backend dry-run.
3. Add a `CHANGELOG.md` entry.
4. Commit as `macxvm | <type>: <description>` and open a pull request against
   `main`. The version prefix is reserved for release commits:
   `macxvm | v1.2.5 | release: ...`.

Read the [Contributing Guidelines](CONTRIBUTING.md) and the
[Code of Conduct](CODE_OF_CONDUCT.md). Report problems through
[GitHub Issues](https://github.com/shadow-x78/macxvm/issues) and security issues
through [SECURITY.md](SECURITY.md).

<a id="license"></a>
## License

Distributed under the [Apache-2.0 License](LICENSE). reims-vgpu, QEMU and
metal2vulkan are separate GPL/LGPL programs built from pinned source and are not
linked into, or shipped with, the Apache-2.0 host binary. See
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and `macxvm backend notices`.

Apple, macOS, Metal, Xcode and the Simulator are trademarks of Apple Inc.
MacXVM is independent and not endorsed by Apple.

---

<div align="center">

Built by <a href="https://github.com/shadow-x78">shadow-x78</a> ·
[Changelog](CHANGELOG.md) ·
[Security](SECURITY.md)

<sub>&copy; 2026 MacXVM</sub>

</div>
