#!/usr/bin/env bash
# MacXVM - Packit source and vendor archives
# https://github.com/shadow-x78/macxvm

set -euo pipefail

VERSION=$(grep -m1 -oP '(?<=^version = ")[^"]+' Cargo.toml)
ARCHIVE="macxvm-${VERSION}.tar.gz"
VENDOR_ARCHIVE="macxvm-vendor-${VERSION}.tar.zst"

cargo vendor vendor >/dev/null 2>&1
tar --use-compress-program="zstd -19 -T0" -cf "${VENDOR_ARCHIVE}" vendor
rm -rf vendor

mkdir -p data
cp -f "${VENDOR_ARCHIVE}" data/
rm -f "${VENDOR_ARCHIVE}"

ARCHIVE_TMP="$(mktemp)"
tar -czf "${ARCHIVE_TMP}" \
    --transform "s,^\.,macxvm-${VERSION}," \
    --exclude=.git \
    --exclude=target \
    --exclude=vendor \
    --exclude=prebuilt \
    --exclude=.kilo \
    --exclude='macxvm-*.tar.gz' \
    --exclude='macxvm-vendor-*.tar.zst' \
    --exclude='./data/macxvm-vendor-*.tar.zst' \
    --exclude='data/macxvm-vendor-*.tar.zst' \
    .
mv -f "${ARCHIVE_TMP}" "${ARCHIVE}"

echo "${ARCHIVE}"
