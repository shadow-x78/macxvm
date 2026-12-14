#!/usr/bin/env bash
# MacXVM - Packit version extractor
# https://github.com/shadow-x78/macxvm

set -euo pipefail
grep -m1 -oP '(?<=^version = ")[^"]+' Cargo.toml
