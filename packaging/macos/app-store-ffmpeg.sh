#!/bin/bash
# Homebrew's FFmpeg is under the GPL, which conflicts with the App Store's terms.
set -euo pipefail

# FFmpeg n9.0.3 and Opus v1.6.1.
ffmpeg_commit=76c070aa057b590b75343e848f8b98b03c496572
opus_commit=22244de5a79bd1d6d623c32e72bf1954b56235be

arch=$1
mkdir -p "$2"
prefix=$(cd "$2" && pwd)
minimum=${MACOSX_DEPLOYMENT_TARGET:?}
jobs=$(sysctl -n hw.ncpu)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fetch() {
    git init -q "$work/$1"
    git -C "$work/$1" fetch -q --depth 1 "$2" "$3"
    git -C "$work/$1" checkout -q FETCH_HEAD
}
fetch opus https://github.com/xiph/opus "$opus_commit"
fetch ffmpeg https://github.com/FFmpeg/FFmpeg "$ffmpeg_commit"

cmake -S "$work/opus" -B "$work/opus-build" -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_SYSTEM_NAME=Darwin -DCMAKE_SYSTEM_PROCESSOR="$arch" \
    -DCMAKE_OSX_ARCHITECTURES="$arch" -DCMAKE_OSX_DEPLOYMENT_TARGET="$minimum" \
    -DCMAKE_INSTALL_PREFIX="$work/opus-installed" -DCMAKE_INSTALL_LIBDIR=lib \
    -DBUILD_SHARED_LIBS=OFF -DOPUS_BUILD_PROGRAMS=OFF -DOPUS_BUILD_TESTING=OFF
cmake --build "$work/opus-build" -j "$jobs"
cmake --install "$work/opus-build"

cross=()
[ "$arch" = "$(uname -m)" ] || cross=(--enable-cross-compile)
cd "$work/ffmpeg"
PKG_CONFIG_LIBDIR="$work/opus-installed/lib/pkgconfig" ./configure \
    --prefix="$prefix" --install-name-dir=@rpath \
    --arch="$arch" --target-os=darwin --cc="clang -arch $arch" ${cross[@]+"${cross[@]}"} \
    --extra-cflags="-mmacosx-version-min=$minimum" --extra-ldflags="-mmacosx-version-min=$minimum" \
    --enable-shared --disable-static --disable-programs --disable-doc --disable-debug \
    --disable-autodetect --enable-videotoolbox --enable-audiotoolbox --enable-libopus ||
    { tail -40 ffbuild/config.log >&2; exit 1; }
grep -qx '#define FFMPEG_LICENSE "LGPL version 2.1 or later"' config.h || {
    echo "app-store-ffmpeg.sh: this FFmpeg is not under the LGPL 2.1" >&2
    exit 1
}
for part in H264_VIDEOTOOLBOX_ENCODER H264_DECODER LIBOPUS_ENCODER LIBOPUS_DECODER; do
    grep -qx "#define CONFIG_$part 1" config_components.h || {
        echo "app-store-ffmpeg.sh: this FFmpeg has no $part, which calls need" >&2
        exit 1
    }
done
make -j "$jobs"
make install

mkdir -p "$prefix/licenses/ffmpeg" "$prefix/licenses/opus"
cp COPYING.LGPLv2.1 LICENSE.md "$prefix/licenses/ffmpeg/"
cp "$work/opus/COPYING" "$prefix/licenses/opus/"
cat >"$prefix/licenses/libraries.txt" <<TEXT
foon.app carries FFmpeg as shared libraries, under the GNU LGPL 2.1 or
later, with Opus, under its BSD license, inside libavcodec. foon's
packaging/macos/app-store-ffmpeg.sh built them from these sources:

FFmpeg: https://github.com/FFmpeg/FFmpeg/archive/$ffmpeg_commit.tar.gz
Opus: https://github.com/xiph/opus/archive/$opus_commit.tar.gz
foon: https://github.com/scrambletools/foon
TEXT
