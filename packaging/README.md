# MacXVM packaging

This directory documents the release channels. The build definitions live next
to the code they package.

| Channel | Format | Definition | State |
| --- | --- | --- | --- |
| GitHub Releases | RPM, DEB, source | `.github/workflows/release.yml` | published for `v1.2.5` |
| Fedora / RHEL / openSUSE | RPM via COPR | `data/macxvm-copr.spec`, `.packit.yaml` | published for Fedora 43–45 |
| Debian / Ubuntu / Mint | DEB via PPA | `debian/` | built on Launchpad; awaiting publication to `ppa:shadow-x78/ppa` (noble) |
| Local | RPM and DEB | `cargo run -p macxvm-xtask -- package --format all` | working |
| Any Linux | source archive | `cargo run -p macxvm-xtask -- source` | working |

## Release flow

1. Update the workspace version and run `scripts/check-versions.sh`.
2. Run `make check`.
3. Build the release packages and source archive.
4. Tag the release and push the tag; the release workflow publishes the assets
   and their `.sha256` files.

The GPU backend is not packaged. `macxvm backend build` builds the pinned
reims-vgpu, QEMU and metal2vulkan sources in the user's data directory.
