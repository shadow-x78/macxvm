# Contributing to MacXVM

The native host is Rust 1.85+ (2021 edition) with GTK4. The Go/AMD-VFIO
implementation is archived at `legacy-go-final` and is not extended.

## Rules

1. **Rust only in the host.** No new Go, no shell wrappers for host logic.
2. **Formatting and lint.** `cargo fmt --all -- --check` and
   `cargo clippy --workspace --all-targets -- -D warnings` must pass.
3. **Tests.** `cargo test --workspace` must pass. Guest, daemon, protocol,
   share, input and settings logic needs a unit test; GTK widgets are exercised
   manually.
4. **Pins and patches.** Backend revisions live in
   `third_party/revisions.toml`; patches are embedded and hash-locked in
   `patches/SHA256SUMS` and the build manifest. Never fetch a mutable branch.
5. **No secrets.** No Apple credentials, serials, OSK values, SSH private keys
   or tokens in commits, tests or fixtures.
6. **Licensing.** Host code is Apache-2.0. reims-vgpu, QEMU and metal2vulkan
   remain separate GPL/LGPL builds from source; do not link them into the host
   binary or ship them in the package.
7. **Docs.** Update `docs/ARCHITECTURE.md`, `docs/COMMANDS.md` or
   `docs/TROUBLESHOOTING.md` with every behaviour change. The legacy docs stay
   under `docs/legacy-go/`.
8. **Commits.** Keep each change focused; do not push to the main repository
   unless the maintainer asks.

## Local checks

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
sha256sum -c patches/SHA256SUMS
cargo run -p macxvm-cli -- backend build --dry-run
cargo run -p macxvm-xtask -- package --format all
```

## Manual QA

A change that touches the runtime needs a real guest on the reference NVIDIA
host:

1. `macxvm doctor`, `macxvm backend verify`.
2. `macxvm desktop mac` / `macxvm apps open mac`; type, click, scroll, shortcuts.
3. Clipboard, share mount, audio, pause/resume, host reboot and `macxvm recover`.
4. `macxvm accept mac --perf-seconds 10`; the 55 fps / 50 ms gates and the
   four-hour soak are release gates.

## Release

The hardware acceptance report is the gate. A release candidate is cut only
after `macxvm accept` and the manual Finder/Metal checks pass; then bump the
workspace version, update the changelog, build the RPM/DEB and tag.
