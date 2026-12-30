#!/bin/bash
# Refuses an app whose FFmpeg has GPL parts, or that carries any other library.
set -euo pipefail

app=$1
frameworks="$app/Contents/Frameworks"
expected="libavcodec libavdevice libavfilter libavformat libavutil libswresample libswscale"
fail() { echo "$(basename "$0"): $*" >&2; exit 1; }

found=$(find "$frameworks" -mindepth 1 -maxdepth 1 -exec basename {} \; | sed -E 's/\.[0-9]+\.dylib$//' | sort | xargs)
[ "$found" = "$expected" ] || fail "the app carries $found, not only $expected"

for library in "$frameworks"/*.dylib; do
    name=$(basename "$library" | cut -d. -f1)
    said=$(LC_ALL=C grep -aoE 'lib[a-z]+ license: [ -~]+' "$library" | sort | uniq -c | xargs || true)
    [ "$said" = "2 $name license: LGPL version 2.1 or later" ] || fail "$library says: ${said:-no license}"
    ! LC_ALL=C grep -aoE -e '--enable-(gpl|nonfree|version3|libx264|libx265)' "$library" >&2 || fail "$library has GPL parts"
done
