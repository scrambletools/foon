#!/usr/bin/env bash
# Installs and runs the packages in DIR on Debian with Raspberry Pi's repository.
set -euo pipefail

dir=${1:?usage: check-raspberry-pi.sh DIR}
export DEBIAN_FRONTEND=noninteractive
# shellcheck source=/dev/null
. /etc/os-release

apt-get update -q
apt-get install -y -q --no-install-recommends ca-certificates curl
pool=https://archive.raspberrypi.com/debian
keyring=$(curl -sSLf --retry 3 "$pool/dists/$VERSION_CODENAME/main/binary-arm64/Packages.gz" | gzip -d |
    awk '/^Package: / { name = $2 } /^Filename: / && name == "raspberrypi-archive-keyring" && !found++ { print $2 }')
curl -sSLf --retry 3 -o /tmp/keyring.deb "$pool/$keyring"
dpkg -i /tmp/keyring.deb
key=$(dpkg -L raspberrypi-archive-keyring | grep -E '\.(gpg|pgp|asc)$' | head -1)
printf 'Types: deb\nURIs: %s/\nSuites: %s\nComponents: main\nSigned-By: %s\n' \
    "$pool" "$VERSION_CODENAME" "$key" >/etc/apt/sources.list.d/raspi.sources
apt-get update -q
apt-cache policy libavcodec61
apt-get install -y -q --no-install-recommends "$dir"/*.deb
foon --version
# The Raspberry Pi 5's kernel has 16 KB pages.
apt-get install -y -q --no-install-recommends binutils
alignments=$(readelf -lW /usr/bin/foon | awk '$1 == "LOAD" { print $NF }')
[ -n "$alignments" ]
for alignment in $alignments; do
    [ $((alignment)) -ge 16384 ]
done
