<div align="center">

# Troubleshooting - MacXVM

[![Version](https://img.shields.io/badge/version-1.2.5-2563eb?style=flat-square&logo=semver)](../CHANGELOG.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-dc2626?style=flat-square)](../LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-16a34a?style=flat-square&logo=rust)
![Platform](https://img.shields.io/badge/platform-Linux-9333ea?style=flat-square&logo=linux)

</div>

---

## Language

<a href="TROUBLESHOOTING.md">🇬🇧 English</a> · <a href="TROUBLESHOOTING_AR.md">🇸🇦 العربية</a>

---

Start with `macxvm doctor` and `macxvm daemon status NAME`. `macxvm diagnose`
collects the same evidence, redacted, into an archive.

## Doctor failures

- **Kernel older than 7.2** — upgrade the kernel; reims-vgpu needs the newer
  udmabuf/map-count behaviour.
- **`/dev/kvm` or `/dev/udmabuf` unopenable** — add the user to `kvm`, check
  the module/udev rule, then log in again. Setup fails before creating a VM.
- **`vm.max_map_count` low** — `sudo sysctl -w vm.max_map_count=1048576` and
  persist it in `/etc/sysctl.d/`.
- **Vulkan 1.3 missing or only llvmpipe** — install/repair the NVIDIA driver;
  MacXVM has no CPU fallback. Reboot after a driver/kernel module update.
- **`nvidia-smi` fails** — userspace and kernel driver versions disagree;
  repair the driver before continuing.
- **No Wayland/X11 session** — run the manager/desktop from the graphical
  session, not a TTY or a headless service.
- **Missing backend dependencies** — install the reims-vgpu list (glib, pixman,
  libslirp, libusb, SPI CE, gnutls, Vulkan tools, CMake/Ninja). `backend build
  --yes` can install them from a terminal with sudo.

## Backend

`macxvm backend build --yes` clones immutable pins, applies the seven patches
with `git apply --check`, and publishes a manifest. A failed patch or missing
dependency stops before publishing; the previous backend stays.

`macxvm backend verify` checks the manifest, `reims-ctl doctor`, `reims-ctl
gpus`, the QEMU device and Vulkan. The backend is not bundled in packages; it
is a setup-time build into the user's data directory.

## Frames are black or the desktop stalls

The pinned QEMU VNC server can accept the RFB client and close after the update
header. The daemon publishes QMP `screendump` frames as a fallback; the guest
screen remains interactive through QMP input. If the desktop window is blank,
restart `macxvm daemon` and reopen `macxvm desktop`. The VNC client now sends
the RFB version and a correctly ordered pixel format; raw QMP screenshots are
available for diagnostics.

## VNC socket missing

A VM made by bare reims-ctl has no VNC socket. Create it with `macxvm create`
(which adds `-vnc unix:<vm>/vnc.sock` and `REIMS_VGPU_WINDOW=0`), or add those
extra args with reims-ctl. Existing AMD/VFIO VMs are not convertible.

## Daemon and QMP

QEMU accepts one QMP client. The daemon is that client; do not run a separate
QMP tool against the same VM while the daemon or desktop is open. Use
`macxvm pause`, `resume`, `stop`, `bench` or `idle`.

If the daemon does not start, check that the VM is running, the SSH key exists,
and the VM has an SSH forward. Read `~/.local/share/reims-ctl/vms/<name>/logs/
daemon.log`. `macxvm recover NAME` removes stale sockets after a crash; it never
touches a live QEMU.

## Black or stale window

`macxvm recover NAME`, then reopen the desktop. A guest reboot closes the VNC
stream and host windows quit; a host sleep reconnects VNC while the socket
exists. If the NVIDIA driver reset, check `macxvm doctor` and `macxvm backend
verify` before reopening.

## Clipboard

`clipboard sync` needs `wl-clipboard` or `xclip` on the host and working SSH.
Each observation is loop-suppressed; a missing host clipboard never erases the
guest. The 1 MiB bound is intentional; images/RTF are not supported yet.

## Shares

`share serve` must be running while the guest mounts. Shares are loopback-only;
the guest reaches them at `10.0.2.2`. The token is the Basic-auth password.
`share mount NAME` is idempotent; `share login NAME` installs a LaunchAgent.
A read-only share refuses PUT/MKCOL/DELETE.

## Camera

Only a USB-backed V4L2 camera can be handed to reims-ctl. A V4L2-only virtual
camera is refused explicitly; a virtual-camera bridge is not part of this
release. Detach when the application no longer needs it.

## Update

`update apply` needs the Ed25519 public key and a manifest signed over version,
URL and artifact SHA-256. It refuses while the VM or daemon is running and only
replaces the executable; the VM disk is never touched. If the signature or hash
fails, nothing changes.

## Acceptance

`macxvm accept NAME` writes a report even when the backend or VM is missing;
those rows fail rather than abort. It compiles/runs a Metal triangle, checks
Xcode and an available simulator, and mounts a read-write share for a guest
write/host read. The Metal HUD screenshot and visual/audio checks are manual.
Run `accept --perf-seconds 10` on the reference NVIDIA host after installation.
