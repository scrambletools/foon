#!/bin/bash
# Homebrew's FFmpeg is under the GPL, which conflicts with the App Store's terms, and carries encryption that isn't Apple's.
set -euo pipefail

arch=$1
mkdir -p "$2"
prefix=$(cd "$2" && pwd)
: "${MACOSX_DEPLOYMENT_TARGET:?}"
root=$(cd "$(dirname "$0")/../.." && pwd)
apple=$("$root/packaging/macos/scramble-media.sh")/apple

"$apple/ffmpeg.sh" "macos-$arch" "$prefix" opus -- --install-name-dir=@rpath \
    --disable-avfoundation --disable-bzlib --disable-iconv --disable-securetransport --disable-zlib
for part in h264_videotoolbox libopus; do
    LC_ALL=C grep -aq "$part" "$prefix"/lib/libavcodec.*.dylib || {
        echo "app-store-ffmpeg.sh: this FFmpeg has no $part, which calls need" >&2
        exit 1
    }
done

mkdir -p "$prefix/licenses/ffmpeg" "$prefix/licenses/opus"
mv "$prefix/licenses/COPYING.LGPLv2.1" "$prefix/licenses/LICENSE.md" "$prefix/licenses/ffmpeg.patch" "$prefix/licenses/ffmpeg/"
mv "$prefix/licenses/opus.txt" "$prefix/licenses/opus/COPYING"
opus=$(sed -n 's/^opus_commit=//p' "$apple/ffmpeg.sh")
cat >"$prefix/licenses/libraries.txt" <<TEXT
foon.app carries FFmpeg as shared libraries, under the GNU LGPL 2.1 or
later, with Opus, under its BSD license, inside libavcodec. foon's
packaging/macos/app-store-ffmpeg.sh built them from these sources, FFmpeg
with the changes in ffmpeg/ffmpeg.patch, which have it use Apple's encryption:

FFmpeg: https://ffmpeg.org/releases/ffmpeg-$(cat "$prefix/version.txt").tar.xz
Opus: https://github.com/xiph/opus/archive/$opus.tar.gz
foon: https://github.com/scrambletools/foon
TEXT
