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
# the package for this release. FOON_CROSS, an architecture such as
# riscv64, builds a package for it on this one, as plaa's build-package.sh
# does, where no computer of its kind builds: on Debian and Ubuntu with
# that architecture's libraries installed beside this one's, on Fedora in
# a root of their own; foon runs here through QEMU, as binfmt_misc lets it.
# FOON_PACKAGE=arch, on Debian, stages foon with its own FFmpeg for packaging/arch/package.sh.
set -euo pipefail

out=${1:?usage: build-package.sh OUT}
cross=${FOON_CROSS:-}
arch_package=
[ "${FOON_PACKAGE:-}" != arch ] || arch_package=1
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
    libraries=(libavcodec-dev libavformat-dev libavutil-dev libavfilter-dev libavdevice-dev
        libswscale-dev libswresample-dev libpipewire-0.3-dev libasound2-dev
        libfontconfig1-dev libfreetype-dev libxkbcommon-dev libwayland-dev)
    tools=(build-essential clang libclang-dev pkg-config curl ca-certificates git file dpkg-dev)
    if [ -n "$arch_package" ]; then
        libraries=(libva-dev libdrm-dev "${libraries[@]:7}")
        tools+=(cmake nasm patchelf autotools-dev)
    fi
    if [ -n "$cross" ]; then
        dpkg --add-architecture "$cross"
        if [ "$ID" = ubuntu ]; then
            # Ubuntu keeps architectures other than amd64 and i386 on its
            # ports archive.
            native=$(dpkg --print-architecture)
            sed -i "/^Types:/a Architectures: $native" /etc/apt/sources.list.d/ubuntu.sources
            suites="$VERSION_CODENAME $VERSION_CODENAME-updates $VERSION_CODENAME-security"
            printf 'Types: deb\nURIs: http://ports.ubuntu.com/ubuntu-ports\nSuites: %s\nComponents: main universe\nArchitectures: %s\nSigned-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg\n' \
                "$suites" "$cross" >/etc/apt/sources.list.d/ports.sources
        fi
        libraries=("${libraries[@]/%/:$cross}")
        tools+=("crossbuild-essential-$cross")
    fi
    apt-get update -q
    if [ -n "$cross" ]; then
        # gcc's libraries must be one version on both architectures, and ports can lag behind, so take the version ports has.
        version=$(apt-cache policy "libgcc-s1:$cross" | sed -n 's/^  Candidate: //p')
        source=$(apt-cache show "libgcc-s1:$cross=$version" | sed -n 's/^Source: \([^ ]*\).*/\1/p')
        source=${source%%$'\n'*}
        if [ -n "$source" ]; then
            printf 'Package: src:%s\nPin: version %s\nPin-Priority: 1001\n' "$source" "$version" \
                >/etc/apt/preferences.d/cross-gcc
        fi
    fi
    apt-get install -y --allow-downgrades --no-install-recommends "${tools[@]}" "${libraries[@]}"
    ;;
fedora)
    kind=rpm
    suffix=${VERSION_SUFFIX:-.fc$VERSION_ID}
    libraries=(libavcodec-free-devel libavformat-free-devel libavutil-free-devel
        libavfilter-free-devel libavdevice-free-devel libswscale-free-devel
        libswresample-free-devel pipewire-devel alsa-lib-devel fontconfig-devel
        freetype-devel libxkbcommon-devel wayland-devel)
    tools=(gcc gcc-c++ clang clang-devel pkgconf-pkg-config curl git file rpm-build)
    if [ -n "$cross" ]; then
        # dnf puts one architecture in a root, so the other's libraries,
        # headers and C runtime go in a root of their own, which clang
        # builds against. Fedora builds RISC-V as an alternative
        # architecture, on its own koji, whose packages are not signed.
        sysroot=/sysroot
        dnf install -y --setopt=install_weak_deps=False "${tools[@]}" lld
        # Fedora's links from / into /usr, which the filesystem package's
        # own scriptlet makes where scriptlets run; here none do.
        mkdir -p "$sysroot/usr/bin" "$sysroot/usr/lib" "$sysroot/usr/lib64"
        for link in bin lib lib64 sbin; do
            ln -sfn "usr/$link" "$sysroot/$link"
        done
        dnf install -y --installroot="$sysroot" --forcearch="$cross" --releasever="$VERSION_ID" \
            --repofrompath="fedora-$cross,https://riscv-koji.fedoraproject.org/repos-dist/f$VERSION_ID/latest/$cross/" \
            --repo="fedora-$cross" --setopt="fedora-$cross.gpgcheck=0" \
            --setopt=install_weak_deps=False --setopt=tsflags=noscripts \
            glibc-devel gcc libstdc++-devel "${libraries[@]}"
    else
        dnf install -y --setopt=install_weak_deps=False "${tools[@]}" "${libraries[@]}"
    fi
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
case ${cross:-$(uname -m)} in
x86_64 | amd64) deb_arch=amd64 rpm_arch=x86_64 rust_arch=x86_64 ;;
aarch64 | arm64) deb_arch=arm64 rpm_arch=aarch64 rust_arch=aarch64 ;;
riscv64) deb_arch=riscv64 rpm_arch=riscv64 rust_arch=riscv64gc ;;
*) echo "build-package.sh: unknown architecture ${cross:-$(uname -m)}" >&2; exit 2 ;;
esac

binaries=$CARGO_TARGET_DIR/release
targeting=()
if [ -n "$cross" ]; then
    # The other architecture's compilers, libraries and headers, for Rust,
    # the C its crates build, pkg-config and bindgen alike.
    target=$rust_arch-unknown-linux-gnu
    rustup target add "$target"
    target_variable=$(tr 'a-z-' 'A-Z_' <<<"$target")
    if [ $kind = deb ]; then
        gnu=$(dpkg-architecture -a"$cross" -qDEB_HOST_GNU_TYPE 2>/dev/null)
        export "CARGO_TARGET_${target_variable}_LINKER=$gnu-gcc"
        export "CC_${target//-/_}=$gnu-gcc" "CXX_${target//-/_}=$gnu-g++"
        export PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_LIBDIR=/usr/lib/$gnu/pkgconfig:/usr/share/pkgconfig
        export BINDGEN_EXTRA_CLANG_ARGS="--target=$gnu -I/usr/include/$gnu"
        foreign=/usr/include/$gnu
    else
        # clang for the other architecture, against the root its
        # libraries went in.
        gnu=$cross-redhat-linux
        for compiler in clang clang++; do
            printf '#!/bin/sh\nexec %s --target=%s --sysroot=%s -fuse-ld=lld "$@"\n' \
                "$compiler" "$gnu" "$sysroot" >"/usr/local/bin/$gnu-$compiler"
            chmod +x "/usr/local/bin/$gnu-$compiler"
        done
        export "CARGO_TARGET_${target_variable}_LINKER=$gnu-clang"
        export "CC_${target//-/_}=$gnu-clang" "CXX_${target//-/_}=$gnu-clang++"
        export PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_SYSROOT_DIR=$sysroot
        export PKG_CONFIG_LIBDIR=$sysroot/usr/lib64/pkgconfig:$sysroot/usr/share/pkgconfig
        export BINDGEN_EXTRA_CLANG_ARGS="--target=$gnu --sysroot=$sysroot"
        # Its programs' loader and libraries, for QEMU to find.
        export QEMU_LD_PREFIX=$sysroot
        foreign=$sysroot/usr/include
    fi
    # ffmpeg-sys-next compiles a check of FFmpeg's version for this
    # computer with the other architecture's include folders, whose C
    # library headers this one's compiler cannot take: it looks there
    # last, past its own.
    cat >/usr/local/bin/foon-host-cc <<SCRIPT
#!/bin/bash
arguments=()
while [ \$# -gt 0 ]; do
    if [ "\$1" = -I ] && [[ "\$2" == $foreign* ]]; then
        arguments+=(-idirafter "\$2")
        shift 2
        continue
    fi
    if [[ "\$1" == -I$foreign* ]]; then
        arguments+=(-idirafter "\${1#-I}")
        shift
        continue
    fi
    arguments+=("\$1")
    shift
done
exec cc "\${arguments[@]}"
SCRIPT
    chmod +x /usr/local/bin/foon-host-cc
    host=$(rustc -vV | sed -n 's/^host: //p')
    export "CC_${host//-/_}=foon-host-cc"
    export DEB_HOST_ARCH=$cross
    targeting=(--target "$target")
    binaries=$CARGO_TARGET_DIR/$target/release
fi

if [ -n "$arch_package" ]; then
    ffmpeg=$CARGO_TARGET_DIR/ffmpeg-${cross:-native}
    rm -rf "$ffmpeg"
    "$root/packaging/arch/ffmpeg.sh" "$ffmpeg" "$cross"
    gnu=$(dpkg-architecture ${cross:+-a"$cross"} -qDEB_HOST_GNU_TYPE 2>/dev/null)
    export PKG_CONFIG_LIBDIR=$ffmpeg/lib/pkgconfig:/usr/lib/$gnu/pkgconfig:/usr/share/pkgconfig
    export RUSTFLAGS="-C link-arg=-Wl,-rpath,/usr/lib/foon -C link-arg=-Wl,-rpath-link,$ffmpeg/lib"
    mkdir -p /usr/lib/foon
    cp -P "$ffmpeg"/lib/*.so.* /usr/lib/foon/
fi

# The installed copy, with its own settings and bus name, not a dev build.
FOON_PRODUCTION=1 cargo build --release --locked --manifest-path "$root/Cargo.toml" \
    -p foon --bin foon "${targeting[@]}"
"$binaries/foon" --version

work=$(mktemp -d)
"$root/scripts/dist-install.sh" "$binaries" "$work/stage" /usr
program=$work/stage/usr/bin/foon
if [ -n "$arch_package" ]; then
    mkdir -p "$work/stage/usr/lib" "$out"
    cp -a /usr/lib/foon "$work/stage/usr/lib/"
    cp -R "$ffmpeg/licenses/." "$work/stage/usr/share/licenses/foon/"
    "${gnu}-strip" --strip-unneeded "$program" "$work"/stage/usr/lib/foon/*.so.*
    tar -C "$work/stage" --owner=0 --group=0 -cf "$out/foon-$version-stage-$rpm_arch.tar" usr
    tar -C "$ffmpeg/sources" -cf "$out/foon-$version-arch-library-sources.tar" .
    ls -l "$out"
    exit
fi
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
            libxkbcommon0 libxkbcommon-x11-0 libx11-6 libx11-xcb1 libxcursor1 libxi6 \
            "avb-endpointd (>= $endpointd)" | list
    } >>"$config"
else
    linked=$(/usr/lib/rpm/rpmdeps --requires "$program" | grep -v '^rtld(')
    {
        echo "overrides:"
        echo "  rpm:"
        echo "    depends:"
        printf '%s\n' "$linked" vulkan-loader mesa-vulkan-drivers libwayland-client \
            libxkbcommon libxkbcommon-x11 libX11 libX11-xcb libXcursor libXi \
            "avb-endpointd >= $endpointd" | list
    } >>"$config"
fi
sed -n '/^overrides:/,$p' "$config"

if ! command -v nfpm >/dev/null; then
    case $(uname -m) in
    x86_64) nfpm_arch=x86_64 ;;
    aarch64) nfpm_arch=arm64 ;;
    *) nfpm_arch=$(uname -m) ;;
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
