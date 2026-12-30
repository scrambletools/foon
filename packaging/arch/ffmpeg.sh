#!/usr/bin/env bash
# Builds the FFmpeg foon's ready-made Arch package carries, on Debian: ffmpeg.sh PREFIX [CROSS]
set -euo pipefail

prefix=${1:?usage: ffmpeg.sh PREFIX [CROSS]}
cross=${2:-}
gnu=$(dpkg-architecture ${cross:+-a"$cross"} -qDEB_HOST_GNU_TYPE 2>/dev/null)
arch=${gnu%%-*}
jobs=$(nproc)
sources=$prefix/sources
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$sources"

fetch() {
    curl -sSLf --retry 5 --retry-all-errors -o "$sources/$1-$3.tar.gz" "https://github.com/$2/archive/$3.tar.gz"
    mkdir "$work/$1"
    tar -xzf "$sources/$1-$3.tar.gz" -C "$work/$1" --strip-components=1
}
# FFmpeg n9.0.3, Opus v1.6.1, x264's stable branch and nv-codec-headers n13.0.19.1.
fetch ffmpeg FFmpeg/FFmpeg 76c070aa057b590b75343e848f8b98b03c496572
fetch opus xiph/opus 22244de5a79bd1d6d623c32e72bf1954b56235be
fetch x264 mirror/x264 31e19f92f00c7003fa115047ce50978bc98c3a0d
fetch nv-codec-headers FFmpeg/nv-codec-headers 88fee5c37318c991a8762d423530f91681e32e3a

static=$work/static
export PKG_CONFIG_LIBDIR=$static/lib/pkgconfig:/usr/lib/$gnu/pkgconfig:/usr/share/pkgconfig
make -s -C "$work/nv-codec-headers" PREFIX="$static" install

cmake -S "$work/opus" -B "$work/opus-build" -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_SYSTEM_NAME=Linux -DCMAKE_SYSTEM_PROCESSOR="$arch" -DCMAKE_C_COMPILER="$gnu-gcc" \
    -DCMAKE_INSTALL_PREFIX="$static" -DCMAKE_INSTALL_LIBDIR=lib -DCMAKE_POSITION_INDEPENDENT_CODE=ON \
    -DBUILD_SHARED_LIBS=OFF -DOPUS_BUILD_PROGRAMS=OFF -DOPUS_BUILD_TESTING=OFF
cmake --build "$work/opus-build" -j "$jobs"
cmake --install "$work/opus-build"

(
    cd "$work/x264"
    # Its own does not know riscv64.
    cp /usr/share/misc/config.sub .
    [ "$arch" = x86_64 ] || export AS="$gnu-gcc"
    ./configure --prefix="$static" --host="$gnu" --cross-prefix="$gnu-" \
        --enable-static --enable-pic --disable-cli --disable-opencl
    make -j "$jobs"
    make install
)

parts=(LIBX264_ENCODER LIBOPUS_ENCODER LIBOPUS_DECODER H264_DECODER MJPEG_DECODER MJPEG_ENCODER
    H264_VAAPI_ENCODER H264_VAAPI_HWACCEL V4L2_INDEV)
nvidia=()
if [ "$arch" != riscv64 ]; then
    nvidia=(--enable-ffnvcodec --enable-cuda --enable-cuvid --enable-nvdec --enable-nvenc)
    parts+=(H264_NVENC_ENCODER H264_NVDEC_HWACCEL)
fi
cd "$work/ffmpeg"
./configure --prefix="$prefix" --arch="$arch" --target-os=linux --enable-cross-compile \
    --cross-prefix="$gnu-" --pkg-config=pkg-config --pkg-config-flags=--static \
    --enable-shared --disable-static --disable-programs --disable-doc --disable-debug \
    --disable-autodetect --enable-gpl --enable-libx264 --enable-libopus --enable-vaapi --enable-libdrm \
    "${nvidia[@]}" ||
    { tail -40 ffbuild/config.log >&2; exit 1; }
for part in "${parts[@]}"; do
    grep -qx "#define CONFIG_$part 1" config_components.h || {
        echo "ffmpeg.sh: this FFmpeg has no $part" >&2
        exit 1
    }
done
make -j "$jobs"
make install
for library in "$prefix"/lib/*.so.*; do
    [ -L "$library" ] || patchelf --set-rpath "\$ORIGIN" "$library"
done

licenses=$prefix/licenses
mkdir -p "$licenses"
cp COPYING.GPLv2 "$licenses/FFmpeg-GPL-2.0.txt"
cp "$work/x264/COPYING" "$licenses/x264-GPL-2.0.txt"
cp "$work/opus/COPYING" "$licenses/Opus.txt"
