#!/usr/bin/env bash
# Makes ready-made Arch packages, in an Arch container of any processor: package.sh ARCH OUT RECIPE=STAGE...
set -euo pipefail

arch=${1:?usage: package.sh ARCH OUT RECIPE=STAGE...}
mkdir -p "${2:?usage: package.sh ARCH OUT RECIPE=STAGE...}"
out=$(readlink -f "$2")
shift 2

pacman -Syu --noconfirm --needed base-devel
id builder 2>/dev/null || useradd -m builder
for pair in "$@"; do
    recipe=${pair%%=*}
    build=$(mktemp -d)
    cp "$recipe"/* "$build/"
    cp "${pair#*=}" "$build/stage.tar"
    cat >>"$build/PKGBUILD" <<'RECIPE'
if [ "$pkgname" = foon ]; then
    depends=("${depends[@]/#ffmpeg*/libva}" 'libdrm')
    license=('(MIT OR Apache-2.0) AND GPL-2.0-or-later AND BSD-3-Clause')
fi
makedepends=()
options=('!strip' '!debug')
source=('stage.tar')
sha256sums=('SKIP')
noextract=('stage.tar')
unset -f prepare build check
package() {
    tar -xf "$srcdir/stage.tar" -C "$pkgdir" --no-same-owner
}
RECIPE
    sed "s/^CARCH=.*/CARCH=$arch/; s/^PKGEXT=.*/PKGEXT=.pkg.tar.zst/" /etc/makepkg.conf >"$build/makepkg.conf"
    chown -R builder "$build"
    (cd "$build" && runuser -u builder -- makepkg --config "$build/makepkg.conf" --nodeps --noconfirm)
    for package in "$build"/*-"$arch".pkg.tar.zst; do
        bsdtar -xOf "$package" .PKGINFO
        cp "$package" "$out/"
    done
done
