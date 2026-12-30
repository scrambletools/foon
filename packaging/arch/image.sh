#!/usr/bin/env bash
# Prints the Docker image to run build.sh in for ARCH, making it for Arch's ports.
set -euo pipefail

arch=${1:?usage: image.sh ARCH}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fetch() { curl -sSLf --retry 5 --retry-all-errors -o "$work/$1" "$2"; }

case $arch in
x86_64)
    echo archlinux:latest
    exit
    ;;
aarch64)
    platform=linux/arm64
    root=$work/root.tar.gz
    fetch root.tar.gz http://os.archlinuxarm.org/os/ArchLinuxARM-aarch64-latest.tar.gz
    fetch root.sig http://os.archlinuxarm.org/os/ArchLinuxARM-aarch64-latest.tar.gz.sig
    fetch keys.gpg https://raw.githubusercontent.com/archlinuxarm/PKGBUILDs/dcd26946ee252447c33dc9b86834c39be58faeb6/core/archlinuxarm-keyring/archlinuxarm.gpg
    echo "6ce771e853f04a38a5b533cb33e61f877b9b06b58b6db051eb8a15d737a2332f  $work/keys.gpg" |
        sha256sum --check --quiet >&2
    gpg --batch --quiet --homedir "$work" --dearmor -o "$work/keyring.gpg" "$work/keys.gpg"
    gpgv --keyring "$work/keyring.gpg" "$work/root.sig" "$root" >&2
    keyring=archlinuxarm
    ;;
riscv64)
    platform=linux/riscv64
    root=$work/root.tar
    fetch root.tar.zst https://riscv.mirror.pkgbuild.com/images/archriscv-latest.tar.zst
    zstd -dq "$work/root.tar.zst" -o "$root"
    keyring=archlinux
    ;;
*)
    echo "image.sh: no Arch for $arch" >&2
    exit 2
    ;;
esac

docker import --platform "$platform" "$root" "foon-arch-root:$arch" >&2
# pacman's sandbox does not work through QEMU.
docker build --platform "$platform" -t "foon-arch:$arch" --build-arg "ROOT=foon-arch-root:$arch" \
    --build-arg "KEYRING=$keyring" - >&2 <<'DOCKERFILE'
ARG ROOT
FROM $ROOT
ARG KEYRING
RUN sed -i '/^\[options\]/a DisableSandbox' /etc/pacman.conf \
    && sed -i 's/^CheckSpace/#&/' /etc/pacman.conf \
    && pacman-key --init && pacman-key --populate "$KEYRING" \
    && { ! pacman -Q linux-aarch64 2>/dev/null || pacman -Rdd --noconfirm linux-aarch64; }
DOCKERFILE
echo "foon-arch:$arch"
