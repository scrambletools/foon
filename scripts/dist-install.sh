#!/usr/bin/env bash
# Installs a built foon and its data files into a system layout, for packages.
#
#   scripts/dist-install.sh BINARY_DIR [DESTDIR] [PREFIX]
#
# BINARY_DIR holds foon from a release build made with FOON_PRODUCTION=1.
# DESTDIR is the staging root (empty for a direct install) and PREFIX
# defaults to /usr.
set -euo pipefail

binaries=${1:?usage: dist-install.sh BINARY_DIR [DESTDIR] [PREFIX]}
destdir=${2:-}
prefix=${3:-/usr}
root=$(cd "$(dirname "$0")/.." && pwd)
id=run.foon
share="$destdir$prefix/share"

install -Dm755 "$binaries/foon" "$destdir$prefix/bin/foon"
install -Dm644 "$root/data/$id.desktop" "$share/applications/$id.desktop"
(cd "$root/data/icons" && find hicolor -type f) | while read -r icon; do
    install -Dm644 "$root/data/icons/$icon" "$share/icons/$icon"
done
# D-Bus starts foon by its name from this file when avb-endpointd wakes it for a ring.
install -d "$share/dbus-1/services"
printf '[D-BUS Service]\nName=%s\nExec=%s/bin/foon --gapplication-service\n' "$id" "$prefix" \
    >"$share/dbus-1/services/$id.service"
chmod 644 "$share/dbus-1/services/$id.service"
install -Dm644 "$root/LICENSE-MIT" "$share/licenses/foon/LICENSE-MIT"
install -Dm644 "$root/LICENSE-APACHE" "$share/licenses/foon/LICENSE-APACHE"
install -Dm644 "$root/docs/THIRD-PARTY.md" "$share/licenses/foon/THIRD-PARTY.md"
for font in "$root"/packaging/licenses/*; do
    install -Dm644 "$font" "$share/licenses/foon/fonts/$(basename "$font")"
done
install -Dm644 "$root/README.md" "$share/doc/foon/README.md"
