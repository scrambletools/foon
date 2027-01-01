#!/bin/bash
# Prints the folder of the scramble-media that Cargo.toml pins.
set -euo pipefail

cd "$(dirname "$0")/../.."
cargo metadata --locked --format-version 1 | python3 -c '
import json, os, sys
print(next(os.path.dirname(p["manifest_path"]) for p in json.load(sys.stdin)["packages"] if p["name"] == "scramble-media"))'
