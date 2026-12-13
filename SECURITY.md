# Security Policy

## Supported versions

The current native release line (`1.1.x`) is supported on Linux x86_64 with the
pinned backend. The archived Go/AMD-VFIO product is at `legacy-go-final` and is
not supported.

## Reporting

Open a private GitHub security advisory on `shadow-x78/macxvm` with:

- affected command or component;
- host distribution, kernel and NVIDIA driver;
- the smallest reproduction;
- whether the guest, host, network or backend is involved.

Do not attach serial numbers, OSK values, SSH private keys, Apple credentials or
unredacted diagnostics. Use `macxvm diagnose` only after reviewing its redaction.

## Trust model

- The guest is untrusted. Guest windows, frames, clipboard text, app lists, audio and
  file contents are bounded and validated before use.
- `macxvm-daemon` is per user. There is no root daemon, no setuid helper and no
  network-wide listener. QMP/VNC/daemon sockets are Unix sockets; WebDAV binds
  loopback with a per-install token.
- The backend is a separate GPL/LGPL program built from pinned source. It is not
  linked into the Apache-2.0 host binary or shipped in its package.
- Apple software, firmware, installer images and keys are never bundled. The
  user provides the macOS asset and is responsible for Apple's terms.
- Updates are Ed25519-signed over version, URL and artifact SHA-256. The
  updater refuses a running VM/daemon and replaces only the executable.
- Diagnostics redact serials, OSK, passwords, tokens, authorization headers and
  SSH keys, and carry a SHA-256 file manifest.

## Dependency audit

Every release is scanned with `cargo audit`, `cargo deny check` and the OSV
database (via MCP) over the locked crates. The 1.1.1 scan covers 168 locked
crates and reports no known vulnerabilities. Three unmaintained-crate advisories
remain on the `zbus` 5 chain (`zbus_names`, `zvariant`, `zvariant_derive`); they
are tracked in `deny.toml` and are not exploitable in this codebase.

The pinned reims-vgpu/QEMU/metal2vulkan sources are not Rust dependencies; they
are built from hash-locked patches and covered by `macxvm backend verify`.

## Out of scope

- Vulnerabilities in macOS, QEMU, reims-vgpu or metal2vulkan; report those
  upstream.
- A user with root who modifies the user's binaries or data directory.
- Hosts without KVM/udmabuf or with a broken NVIDIA driver; `macxvm doctor`
  reports those before any VM is created.

## Updates

Security fixes follow the changelog. A release that distributes a backend
binary must also distribute its corresponding source and the GPL/LGPL texts;
the first release builds the backend at setup instead.
