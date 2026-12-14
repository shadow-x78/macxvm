<div align="center">

# Release Process - MacXVM

[![Version](https://img.shields.io/badge/version-1.2.5-2563eb?style=flat-square&logo=semver)](../CHANGELOG.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-dc2626?style=flat-square)](../LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-16a34a?style=flat-square&logo=rust)
![Platform](https://img.shields.io/badge/platform-Linux-9333ea?style=flat-square&logo=linux)

</div>

---

## Language

<a href="RELEASE.md">🇬🇧 English</a> · <a href="RELEASE_AR.md">🇸🇦 العربية</a>

---

The hardware acceptance report is the hardware gate. Software releases may be
published from the Phase 6 harness before that report exists; the report is
required before claiming hardware-supported status on the reference NVIDIA
host.

## Gate

1. `macxvm doctor` and `macxvm backend verify` pass.
2. macOS 26.4+ installs, boots and reboots.
3. `macxvm accept mac --perf-seconds 10` passes; `>= 55 fps`, `<= 50 ms`,
   Metal triangle, Xcode/simulator and WebDAV write/read.
4. The Metal HUD screenshot, Safari audio and visual checks are manual.
5. Wayland GNOME, KDE and X11; host reboot; four-hour soak.

A failed item blocks a hardware-supported tag. The report is attached to
the release when available.

## Prepare

```sh
# set Cargo.toml [workspace.package].version and README/CHANGELOG to the release
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
sha256sum -c patches/SHA256SUMS
cargo run -q -p macxvm-cli -- backend build --dry-run
cargo run -q -p macxvm-xtask -- source
cargo run -q -p macxvm-xtask -- package --format all
```

The source archive is `target/package/macxvm-<version>-source.tar.gz`, built by
`git archive` from the release commit. The packages contain the four binaries,
desktop entry, icon, licenses and native docs; the GPU backend is not bundled.
Release assets use the published names `macxvm-<version>-source.tar.gz`,
`macxvm_amd64.deb` and `macxvm_x86_64.rpm`, each with a `.sha256` file.
COPR and PPA definitions are in `.packit.yaml` and `debian/`; their release
steps are in [PACKAGING.md](PACKAGING.md).

## Update manifest

The signed manifest uses `macxvm-update-v1` and signs
`version + "\n" + url + "\n" + sha256` with Ed25519. Publish the public key
separately. `macxvm update apply` refuses a running VM or daemon and replaces
only the executable, preserving the VM disk.

## QEMU and licenses

A release that distributes a backend binary must also distribute the
corresponding source and the GPL/LGPL texts. This release does not bundle the
backend: setup builds reims-vgpu, QEMU and metal2vulkan from the pins in
`third_party/revisions.toml` and the patches in `patches/`, whose SHA-256
values are locked and recorded in the backend manifest. `NOTICE`,
`THIRD_PARTY_NOTICES.md` and `macxvm backend notices` state the obligations.

## Publish

```sh
git tag -a v<version> -m "MacXVM <version>"
git push origin v<version>
```

The release workflow checks that the tag equals the workspace version, builds
the RPM/DEB and source archive, writes `SHA256SUMS`, and uploads them with the
changelog section as notes. Do not push if the gate has not passed.

## Current

The workspace is `1.2.5` and `v1.2.5` is the current software release. The
hardware acceptance report on the reference NVIDIA host remains the gate for
claiming hardware support, not for publishing the software artifacts.
