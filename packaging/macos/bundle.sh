#!/bin/bash
# Builds foon.app on macOS, carrying the FFmpeg libraries it links from
# Homebrew (brew install ffmpeg), signed ad hoc unless an identity is
# given. Apple Silicon runs nothing unsigned.
#
#   packaging/macos/bundle.sh [--out DIR]
#
# FOON_PRODUCTION=1 makes the release build, foon.app with the ID
# run.foon; without it the app is foon-dev.app, run.foon.dev, with its
# own settings.
#
# FOON_SIGN_IDENTITY signs with that identity, from the keychain
# FOON_SIGN_KEYCHAIN when given, unlocked with
# FOON_SIGN_KEYCHAIN_PASSWORD. An ad hoc signature changes with every
# build, so macOS asks for the camera and the microphone again; a lasting
# one, such as a local certificate's, keeps what was allowed.
#
# foon reaches the network through the BPF devices, which plaa's
# installer opens to the access_bpf group.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
here="$root/packaging/macos"
out="$root/target/macos"
while [ $# -gt 0 ]; do
    case "$1" in
        --out) out=$2; shift ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
    shift
done

version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)
if [ -n "${FOON_PRODUCTION:-}" ]; then
    name=foon; id=run.foon
else
    name=foon-dev; id=run.foon.dev
fi
brew=$(brew --prefix)

cargo build --release --locked -p foon --manifest-path "$root/Cargo.toml"

app="$out/$name.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Frameworks" "$app/Contents/Resources/licenses/fonts"
cp "$root/target/release/foon" "$app/Contents/MacOS/"
cp "$root/LICENSE-MIT" "$root/LICENSE-APACHE" "$root/docs/THIRD-PARTY.md" \
    "$app/Contents/Resources/licenses/"
cp "$root"/packaging/licenses/* "$app/Contents/Resources/licenses/fonts/"

# Whether a library is macOS's own, which every Mac has.
system() {
    case $1 in
        /usr/lib/* | /System/*) return 0 ;;
        *) return 1 ;;
    esac
}
# The libraries a Mach-O file links, as its load commands name them.
linked() { otool -L "$1" | tail -n +2 | awk '{print $1}'; }
# Where a linked library is, with @rpath and @loader_path looked up in the
# linking file's folder, then Homebrew's.
located() {
    local library=$1 from=$2
    case $library in
        @rpath/* | @loader_path/*)
            local leaf=${library#*/}
            for folder in "$from" "$brew/lib"; do
                [ -e "$folder/$leaf" ] && { echo "$folder/$leaf"; return; }
            done
            echo "bundle.sh: cannot find $library, linked from $from" >&2
            return 1
            ;;
        *) echo "$library" ;;
    esac
}

# Each library foon links outside macOS, then each one those link, until
# none is left.
frameworks="$app/Contents/Frameworks"
queue=()
while read -r library; do
    system "$library" || queue+=("$(located "$library" "$root/target/release")")
done < <(linked "$app/Contents/MacOS/foon")
copied=()
while [ ${#queue[@]} -gt 0 ]; do
    source=${queue[0]}
    queue=("${queue[@]:1}")
    leaf=$(basename "$source")
    [ -e "$frameworks/$leaf" ] && continue
    real=$(realpath "$source")
    cp "$real" "$frameworks/$leaf"
    chmod 644 "$frameworks/$leaf"
    copied+=("$real")
    while read -r library; do
        system "$library" && continue
        [ "$(basename "$library")" = "$leaf" ] && continue
        queue+=("$(located "$library" "$(dirname "$real")")")
    done < <(linked "$real")
done

# Everything names the copies by @rpath, found in Frameworks: from foon
# through its rpath, from each library through @loader_path. Other places
# to look go, so a Mac with Homebrew still loads the app's own copies.
rpaths() { otool -l "$1" | awk '$1 == "cmd" && $2 == "LC_RPATH" {getline; getline; print $2}'; }
unlook() {
    local path
    while read -r path; do
        [ -n "$path" ] && install_name_tool -delete_rpath "$path" "$1" 2>/dev/null
    done < <(rpaths "$1")
}
point() {
    local file=$1 library leaf
    while read -r library; do
        system "$library" && continue
        leaf=$(basename "$library")
        [ "$library" = "@rpath/$leaf" ] && continue
        install_name_tool -change "$library" "@rpath/$leaf" "$file" 2>/dev/null
    done < <(linked "$file")
}
for library in "$frameworks"/*.dylib; do
    install_name_tool -id "@rpath/$(basename "$library")" "$library" 2>/dev/null
    point "$library"
    unlook "$library"
    install_name_tool -add_rpath @loader_path "$library" 2>/dev/null
done
point "$app/Contents/MacOS/foon"
unlook "$app/Contents/MacOS/foon"
install_name_tool -add_rpath @executable_path/../Frameworks "$app/Contents/MacOS/foon" 2>/dev/null

# The app claims the newest macOS any part of it needs.
minimum=11.0
newer() {
    awk -v a="$1" -v b="$2" 'BEGIN {
        n = split(a, x, "."); m = split(b, y, ".")
        for (i = 1; i <= (n > m ? n : m); i++) {
            if (x[i] + 0 > y[i] + 0) exit 0
            if (x[i] + 0 < y[i] + 0) exit 1
        }
        exit 1
    }'
}
for file in "$app/Contents/MacOS/foon" "$frameworks"/*.dylib; do
    minos=$(vtool -show-build "$file" | awk '$1 == "minos" {print $2; exit}')
    if [ -n "$minos" ] && newer "$minos" "$minimum"; then
        minimum=$minos
    fi
done

# Each library's Homebrew formula, version, license and source, with the
# formula's license files.
{
    echo "foon.app carries these libraries, built by Homebrew (https://brew.sh)."
    echo "Each one's source is at the address given."
    echo
    for real in "${copied[@]}"; do
        keg=${real%/lib/*}
        formula=$(basename "$(dirname "$keg")")
        info=$(brew info --json=v2 "$formula" 2>/dev/null || true)
        printf '%s %s (%s): %s\n    %s\n' "$(basename "$real")" "$(basename "$keg")" "$formula" \
            "$(plutil -extract formulae.0.license raw -o - - <<<"$info" 2>/dev/null || echo unknown)" \
            "$(plutil -extract formulae.0.urls.stable.url raw -o - - <<<"$info" 2>/dev/null || true)"
        mkdir -p "$app/Contents/Resources/licenses/$formula"
        find "$keg" -maxdepth 1 -type f \( -iname 'LICENSE*' -o -iname 'COPYING*' -o -iname 'COPYRIGHT*' \
            -o -iname 'NOTICE*' \) -exec cp {} "$app/Contents/Resources/licenses/$formula/" \;
    done
} >"$app/Contents/Resources/licenses/libraries.txt"

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>$name</string>
    <key>CFBundleDisplayName</key><string>$name</string>
    <key>CFBundleIdentifier</key><string>$id</string>
    <key>CFBundleExecutable</key><string>foon</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>$version</string>
    <key>LSMinimumSystemVersion</key><string>$minimum</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSMicrophoneUsageDescription</key><string>foon sends the microphone to the computer you're in a call with.</string>
    <key>NSCameraUsageDescription</key><string>foon sends the camera to the computer you're in a call with, while the call's camera is on.</string>
    <key>NSHumanReadableCopyright</key><string>MIT OR Apache-2.0</string>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist" >/dev/null

xattr -cr "$app"
# The hardened runtime, which notarization asks for; under it the camera
# and the microphone take entitlements.
sign=(--force --options runtime --sign "${FOON_SIGN_IDENTITY:--}")
if [ -n "${FOON_SIGN_KEYCHAIN:-}" ]; then
    security unlock-keychain -p "${FOON_SIGN_KEYCHAIN_PASSWORD:-}" "$FOON_SIGN_KEYCHAIN"
    sign+=(--keychain "$FOON_SIGN_KEYCHAIN")
fi
if [ -n "${FOON_SIGN_IDENTITY:-}" ] && [ "$FOON_SIGN_IDENTITY" != - ]; then
    sign+=(--timestamp)
fi
for library in "$frameworks"/*.dylib; do
    codesign "${sign[@]}" "$library"
done
# An ad hoc signature names no team, so the app may only load the
# libraries it carries with library validation off.
entitlements="$here/foon.entitlements"
if [ "${FOON_SIGN_IDENTITY:--}" = - ]; then
    entitlements=$(mktemp -d)/foon.entitlements
    sed 's#^</dict>#    <key>com.apple.security.cs.disable-library-validation</key>\
    <true/>\
</dict>#' "$here/foon.entitlements" >"$entitlements"
    plutil -lint "$entitlements" >/dev/null
fi
codesign "${sign[@]}" --entitlements "$entitlements" "$app"
codesign --verify --strict --deep "$app"
"$app/Contents/MacOS/foon" --version
echo "$app, for macOS $minimum and later, with $(find "$frameworks" -name '*.dylib' | wc -l | tr -d ' ') libraries"
