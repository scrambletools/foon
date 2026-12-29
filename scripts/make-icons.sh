#!/usr/bin/env bash
# Renders foon's icons from data/icons/foon-icon.svg, as triib's
# make-icons.sh does: the hicolor PNGs and the scalable SVG the Linux
# packages install, the 1024-pixel PNG the macOS bundle takes, the
# Windows .ico, the pictures of the Microsoft Store's package, and the raw
# 64-pixel RGBA foon gives its windows. Run it
# again whenever the SVG changes. Needs rsvg-convert (librsvg) and
# ImageMagick.
#
#   scripts/make-icons.sh
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
svg=$root/data/icons/foon-icon.svg
id=run.foon
hicolor=$root/data/icons/hicolor
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

for size in 16 22 24 32 48 64 96 128 256 512; do
    mkdir -p "$hicolor/${size}x$size/apps"
    rsvg-convert -w "$size" -h "$size" "$svg" -o "$hicolor/${size}x$size/apps/$id.png"
done
mkdir -p "$hicolor/scalable/apps"
cp "$svg" "$hicolor/scalable/apps/$id.svg"

rsvg-convert -w 1024 -h 1024 "$svg" -o "$root/data/icons/foon-1024.png"

# The window's icon as straight RGBA bytes, which foon hands to iced
# as they are, so it needs no PNG decoder.
magick "$hicolor/64x64/apps/$id.png" -depth 8 "RGBA:$root/data/icons/window-64.rgba"

ico=()
for size in 16 20 24 32 40 48 64 96 128 256; do
    rsvg-convert -w "$size" -h "$size" "$svg" -o "$work/$size.png"
    ico+=("$work/$size.png")
done
magick "${ico[@]}" "$root/packaging/windows/foon.ico"

# The Microsoft Store package's: the Start tile and the Store's logo at 100
# and 200 percent, and the taskbar's at its own sizes, without a plate.
assets=$root/packaging/windows/msix
mkdir -p "$assets"
for scale in 100 200; do
    for logo in Square150x150Logo:150 Square44x44Logo:44 StoreLogo:50; do
        size=$((${logo#*:} * scale / 100))
        rsvg-convert -w "$size" -h "$size" "$svg" -o "$assets/${logo%:*}.scale-$scale.png"
    done
done
for size in 16 24 32 48 256; do
    rsvg-convert -w "$size" -h "$size" "$svg" \
        -o "$assets/Square44x44Logo.targetsize-${size}_altform-unplated.png"
done

echo "Rendered the icons from $svg"
