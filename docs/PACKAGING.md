<div align="center">

# Packaging Guide - MacXVM

[![Version](https://img.shields.io/badge/version-1.2.5-2563eb?style=flat-square&logo=semver)](../CHANGELOG.md)
[![License](https://img.shields.io/badge/license-Apache--2.0-dc2626?style=flat-square)](../LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-16a34a?style=flat-square&logo=rust)
![Platform](https://img.shields.io/badge/platform-Linux-9333ea?style=flat-square&logo=linux)

</div>

---

## Table of Contents

- [Version synchronization](#version-synchronization)
- [Packaging matrix](#packaging-matrix)
- [Local packages](#local-packages)
- [Source archives](#source-archives)
- [Fedora / RHEL / openSUSE (COPR)](#fedora--rhel--opensuse-copr)
- [Debian / Ubuntu / Linux Mint (.deb)](#debian--ubuntu--linux-mint-deb)
- [GitHub releases](#github-releases)
- [Signing and checksums](#signing-and-checksums)
- [License](#license)

---

## Version synchronization

The workspace version in `Cargo.toml` is the source of truth. A release must
update every consumer before tagging:

- `Cargo.toml` - `[workspace.package].version`
- `data/macxvm-copr.spec` - `%global version`
- `debian/changelog` - the first entry
- `README.md`, `README_AR.md` and the `docs/*.md` badges
- `CHANGELOG.md` - a `## [X.Y.Z]` section

`scripts/check-versions.sh` verifies the consumers above and runs in CI.

## Packaging matrix

| Channel | Format | Configuration | Status |
| --- | --- | --- | --- |
| GitHub Releases | RPM, DEB, source | `.github/workflows/release.yml` | Published for `v1.2.5` |
| Fedora / RHEL / openSUSE | RPM via COPR | `data/macxvm-copr.spec`, `.packit.yaml` | Prepared; submit the COPR project |
| Debian / Ubuntu / Mint | DEB via PPA | `debian/` | Prepared; upload after review |
| Local Linux | RPM and DEB | `macxvm-xtask package` | Working |
| Any Linux | source tarball | `macxvm-xtask source` | Working |

The GPU backend is not bundled. `macxvm backend build` clones and builds the
pinned reims-vgpu, QEMU and metal2vulkan sources per user, so the packages stay
small and the backend can follow NVIDIA driver updates.

## Local packages

Build the release binaries and both package formats:

```bash
cargo build --release --workspace
cargo run -q -p macxvm-xtask -- package --format all
```

The output is written to `target/package/`:

```text
macxvm-1.2.5-1.x86_64.rpm
macxvm_1.2.5_amd64.deb
```

Build only one format with `--format rpm` or `--format deb`.

## Source archives

The release source archive is a `git archive` of the tagged commit:

```bash
cargo run -q -p macxvm-xtask -- source
```

The Packit archive action produces two files for COPR:

```bash
bash scripts/packit-archive.sh
```

- `macxvm-1.2.5.tar.gz` - source tree
- `macxvm-vendor-1.2.5.tar.zst` - vendored crates

Both archives are excluded from the source tree and staged in `data/` for the
COPR build.

## Fedora / RHEL / openSUSE (COPR)

COPR builds from source and needs the vendored crates:

1. Push the repository to GitHub.
2. Create the COPR project `shadow-x78/macxvm`.
3. Connect the repository to Packit and run `packit build in copr`.
4. After the project is published, install it:

```bash
sudo dnf copr enable shadow-x78/macxvm -y
sudo dnf install macxvm -y
```

The spec is `data/macxvm-copr.spec`; `packit-archive.sh` supplies `Source0` and
`Source1`. The RPM package requires `gtk4`, `vulkan-loader`, `openssh-clients`
and `tar`. The backend is built after installation by the user.

Packit triggers the COPR build from pull requests. The first successful run
creates `shadow-x78/macxvm`; later runs refresh the same project.

## Debian / Ubuntu / Linux Mint (.deb)

The Debian source package lives in `debian/` and uses debhelper. Build it with:

```bash
scripts/package-deb.sh
```

The script builds the release binaries, stages them in `prebuilt/`, and runs
`dpkg-buildpackage -b -uc -us`. The resulting `.deb` is written to the parent
directory. Remove `prebuilt/` afterwards to keep the tree clean.

For a source-only upload to the PPA:

```bash
dpkg-buildpackage -S -uc -us
dput ppa:shadow-x78/ppa ../macxvm_1.2.5-1_source.changes
```

The PPA build uses the `prebuilt/` binaries when they are staged, so Launchpad
does not need a newer Rust toolchain. A clean source build needs Rust 1.85 or
newer and GTK4 development headers.

## GitHub releases

The release workflow builds the RPM, DEB and source archive, writes a SHA-256
file for each asset, and publishes them on the tagged release. The tag must be
signed and must match `Cargo.toml`.

## Signing and checksums

Every release asset has a sibling `.sha256` file. Verify a download with:

```bash
sha256sum -c macxvm_1.2.5_amd64.deb.sha256
```

The release workflow runs only after the hardware acceptance job succeeds.

## License

MacXVM is licensed under Apache-2.0. The package installs `LICENSE`, `NOTICE`
and `THIRD_PARTY_NOTICES.md` under the documentation directory.
