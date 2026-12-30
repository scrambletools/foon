#!/usr/bin/env bash
# Installs and runs what ARCHIVE holds in a fresh Arch container, which must not need Arch's FFmpeg.
set -euo pipefail

archive=${1:?usage: check.sh ARCHIVE}
pacman -Syu --noconfirm --needed binutils
unpacked=$(mktemp -d)
tar -xf "$archive" -C "$unpacked"
(set +o pipefail && yes '' | sh "$unpacked"/*/install.sh)
foon --version
gptpd --version
avb-endpointd --version
getcap /usr/lib/avb-endpointd/avb-netraw | grep cap_net_raw
for file in /usr/bin/foon /usr/bin/gptpd /usr/bin/avb-endpointd /usr/lib/avb-endpointd/avb-netraw /usr/lib/foon/*.so.*; do
    libraries=$(ldd "$file")
    if grep 'not found' <<<"$libraries"; then exit 1; fi
    if grep -E '/(libav|libsw)' <<<"$libraries" | grep -v '/usr/lib/foon/'; then exit 1; fi
done
"$(dirname "$0")/../linux/check-x11.sh"
