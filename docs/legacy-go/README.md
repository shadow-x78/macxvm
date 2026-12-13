# Legacy Go implementation

This directory preserves the documentation of the Go/AMD-VFIO implementation
that preceded the native Rust runtime. The code is tagged `legacy-go-final`.

Why it is archived:

- It requires a second AMD GPU passed through by VFIO and a host with VT-d.
- It cannot use the NVIDIA GPU on the reference host.
- It manages a full macOS desktop, not individual macOS applications.

The Rust product in the repository root replaces it: a native GTK4 Linux
client driving `reims-ctl`/QEMU with a paravirtual NVIDIA-backed Vulkan GPU,
rootless app windows, and a full-desktop fallback.

Old AMD/VFIO VM disks are not convertible to the reims-vgpu runtime. The
`legacy-go-final` binary and tag remain the only way to run them. Do not copy
their OpenCore images, identities, or NVRAM into a reims-ctl VM.

The Go source, resources, tests, scripts and screenshots are removed from the
current tree; the complete product is recoverable from the `legacy-go-final`
tag. Documentation, changelog, license, security policy, contributing guide and
the old README are copied here.
