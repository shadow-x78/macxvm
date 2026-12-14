#!/usr/bin/env bash
# MacXVM - build a Debian binary package
# https://github.com/shadow-x78/macxvm

set -euo pipefail

cd "$(dirname "$0")/.."

cargo build --release --workspace --locked

rm -rf prebuilt
mkdir -p prebuilt
for binary in macxvm macxvm-daemon macxvm-ui macxvm-xtask; do
    cp "target/release/${binary}" prebuilt/
done

dpkg-buildpackage -b -uc -us
