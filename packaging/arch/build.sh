#!/usr/bin/env bash
# Builds the Arch package from packaging/arch/foon, as someone using the
# PKGBUILD would, but from SOURCE, an archive of this tree, rather than
# the tag's, in a fresh Arch container, as plaa's build-arch.sh does.
# Then it installs the package, without avb-endpointd, which Arch does
# not carry, and checks that foon runs.
#
#   git archive --prefix=foon-0.1.0/ -o foon-0.1.0.tar.gz HEAD
#   docker run --rm -v "$PWD:/work" -w /work archlinux:latest \
#       packaging/arch/build.sh foon-0.1.0.tar.gz dist-arch
#
# The archive's name and folder must carry the PKGBUILD's pkgver.
set -euo pipefail

source_archive=$(readlink -f "${1:?usage: build.sh SOURCE OUT}")
out=${2:?usage: build.sh SOURCE OUT}
recipe=$(cd "$(dirname "$0")/foon" && pwd)

pacman -Syu --noconfirm --needed base-devel
# makepkg runs as a regular user, so the dependencies go in first;
# avb-endpointd, which Arch does not carry, the build does not need.
# shellcheck source=/dev/null disable=SC2154
(. "$recipe/PKGBUILD" &&
    printf '%s\n' "${depends[@]}" "${makedepends[@]}" | grep -v '^avb-endpointd' |
    xargs pacman -S --noconfirm --needed)
useradd -m builder
build=$(mktemp -d)
cp "$recipe/PKGBUILD" "$source_archive" "$build/"
chown -R builder "$build"
mkdir -p "$out"
(cd "$build" && runuser -u builder -- makepkg --nocheck --noconfirm --nodeps)
cp "$build"/foon-[0-9]*.pkg.tar.* "$out/"
ls -l "$out"

pacman -U --noconfirm --nodeps --nodeps "$out"/foon-[0-9]*.pkg.tar.*
foon --version
