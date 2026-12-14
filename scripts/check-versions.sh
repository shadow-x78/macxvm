#!/usr/bin/env bash
# MacXVM - verify release version consumers
# https://github.com/shadow-x78/macxvm

set -euo pipefail

VERSION=$(grep -m1 -oP '(?<=^version = ")[^"]+' Cargo.toml)
fail=0

check() {
    local label="$1"
    local file="$2"
    local pattern="$3"
    if ! grep -q "${pattern}" "${file}"; then
        echo "missing ${label} ${VERSION} in ${file}" >&2
        fail=1
    fi
}

check "COPR spec" data/macxvm-copr.spec "^%global version ${VERSION}$"
check "Debian changelog" debian/changelog "^macxvm (${VERSION}-1)"
check "README badge" README.md "version-${VERSION}-"
check "Arabic README badge" README_AR.md "version-${VERSION}-"
check "changelog entry" CHANGELOG.md "## \[${VERSION}\]"

for doc in docs/*.md; do
    check "documentation badge" "$doc" "version-${VERSION}-"
done

if [ "${fail}" -ne 0 ]; then
    echo "version ${VERSION} is not consistent" >&2
    exit 1
fi

echo "version ${VERSION} is consistent"
