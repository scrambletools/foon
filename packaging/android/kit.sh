#!/bin/bash
# Prints the folder of a crate foon is built from: kit.sh scramble-media
set -euo pipefail

cargo metadata --format-version 1 --locked --manifest-path "$(dirname "$0")/../../Cargo.toml" |
    jq -r --arg name "${1:?usage: kit.sh CRATE}" \
        '.packages[] | select(.name == $name) | .manifest_path | rtrimstr("/Cargo.toml")'
