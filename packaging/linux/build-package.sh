#!/usr/bin/env bash
# Builds foon's package for the release of Debian, Ubuntu or Fedora this
# runs on, as root in a fresh container of it, which build.sh beside it
# starts: a .deb or an .rpm whose dependencies are what foon links, read
# from it by dpkg-shlibdeps or rpmdeps, as FFmpeg's libraries change
# names from release to release, and the libraries foon loads as it runs.
#
#   build-package.sh OUT
#
# The source is this script's tree, which may be read-only. Builds go to
# CARGO_TARGET_DIR, /target by default. VERSION_SUFFIX, such as
# ~debian13, names the release in the package's version; it defaults to
# one made from /etc/os-release, which foon's updater reads back to pick
# the package for this release.
set -euo pipefail

out=${1:?usage: build-package.sh OUT}
root=$(cd "$(dirname "$0")/../.." && pwd)
nfpm_version=${NFPM_VERSION:-2.43.0}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/target}

# shellcheck source=/dev/null
. /etc/os-release
case $ID in
debian | ubuntu)
    kind=deb
    suffix=${VERSION_SUFFIX:-~$ID$VERSION_ID}
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -q
    apt-get install -y --no-install-recommends \
        build-essential clang libclang-dev pkg-config curl ca-certificates git file dpkg-dev \
        libavcodec-dev libavformat-dev libavutil-dev libavfilter-dev libavdevice-dev \
        libswscale-dev libswresample-dev libpipewire-0.3-dev libasound2-dev \
        libfontconfig1-dev libfreetype-dev libxkbcommon-dev libwayland-dev
    ;;
fedora)
    kind=rpm
    suffix=${VERSION_SUFFIX:-.fc$VERSION_ID}
    dnf install -y --setopt=install_weak_deps=False \
        gcc gcc-c++ clang clang-devel pkgconf-pkg-config curl git file rpm-build \
        libavcodec-free-devel libavformat-free-devel libavutil-free-devel \
        libavfilter-free-devel libavdevice-free-devel libswscale-free-devel \
        libswresample-free-devel pipewire-devel alsa-lib-devel fontconfig-devel \
        freetype-devel libxkbcommon-devel wayland-devel
    ;;
*)
    echo "build-package.sh: no package for $ID" >&2
    exit 2
    ;;
esac

if ! command -v cargo >/dev/null; then
    curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
fi
# shellcheck source=/dev/null
[ -f "${CARGO_HOME:-$HOME/.cargo}/env" ] && . "${CARGO_HOME:-$HOME/.cargo}/env"
# The tree belongs to someone else, which git otherwise refuses to read.
git config --global --add safe.directory '*'

version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)
case $(uname -m) in
x86_64) deb_arch=amd64 rpm_arch=x86_64 ;;
aarch64) deb_arch=arm64 rpm_arch=aarch64 ;;
*) echo "build-package.sh: unknown architecture $(uname -m)" >&2; exit 2 ;;
esac

# The installed copy, with its own settings and bus name, not a dev build.
FOON_PRODUCTION=1 cargo build --release --locked --manifest-path "$root/Cargo.toml" -p foon --bin foon
binaries=$CARGO_TARGET_DIR/release
"$binaries/foon" --version

work=$(mktemp -d)
"$root/scripts/dist-install.sh" "$binaries" "$work/stage" /usr
program=$work/stage/usr/bin/foon
# The daemon at least as new as the library foon is built with.
endpointd=$(sed -n -e 's/^avb-endpointd = "\([^"]*\)".*/\1/p' \
    -e 's/^avb-endpointd = {.*version = "\([^"]*\)".*/\1/p' "$root/Cargo.toml")
[ -n "$endpointd" ] || { echo "build-package.sh: no avb-endpointd version in Cargo.toml" >&2; exit 2; }

# What foon links, as package names or as the libraries' names, and what
# it loads as it runs: the window system's libraries and Vulkan, with
# Mesa's drivers, whose software one draws where no graphics card can.
# Then avb-endpointd, whose avb-netraw opens foon's raw sockets for AVB
# calls; it brings gptpd with it.
config=$work/nfpm.yaml
cp "$root/packaging/nfpm.yaml" "$config"
list() { sed 's/^/        - /'; }
if [ $kind = deb ]; then
    mkdir -p "$work/shlibs/debian"
    printf 'Source: foon\n\nPackage: foon\nArchitecture: any\n' >"$work/shlibs/debian/control"
    linked=$(cd "$work/shlibs" && dpkg-shlibdeps -O "-e$program" |
        sed -n 's/^shlibs:Depends=//p' | sed 's/, /\n/g')
    {
        echo "overrides:"
        echo "  deb:"
        echo "    depends:"
        printf '%s\n' "$linked" libvulkan1 mesa-vulkan-drivers libwayland-client0 \
            libxkbcommon0 "avb-endpointd (>= $endpointd)" | list
    } >>"$config"
else
    linked=$(/usr/lib/rpm/rpmdeps --requires "$program" | grep -v '^rtld(')
    {
        echo "overrides:"
        echo "  rpm:"
        echo "    depends:"
        printf '%s\n' "$linked" vulkan-loader mesa-vulkan-drivers libwayland-client \
            libxkbcommon "avb-endpointd >= $endpointd" | list
    } >>"$config"
fi
sed -n '/^overrides:/,$p' "$config"

if ! command -v nfpm >/dev/null; then
    case $(uname -m) in
    x86_64) nfpm_arch=x86_64 ;;
    aarch64) nfpm_arch=arm64 ;;
    esac
    curl -sSLf "https://github.com/goreleaser/nfpm/releases/download/v$nfpm_version/nfpm_${nfpm_version}_Linux_$nfpm_arch.tar.gz" |
        tar -xz -C /usr/local/bin nfpm
fi
mkdir -p "$out"
cd "$work"
if [ $kind = deb ]; then
    VERSION=$version RELEASE="1$suffix" ARCH=$deb_arch nfpm package -f "$config" -p deb -t "$out/"
else
    VERSION=$version RELEASE="1$suffix" ARCH=$rpm_arch nfpm package -f "$config" -p rpm -t "$out/"
fi
ls -l "$out"
