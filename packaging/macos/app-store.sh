#!/bin/bash
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
here="$root/packaging/macos"
out="$root/target/app-store"
while [ $# -gt 0 ]; do
    case "$1" in
        --out) out=$2; shift ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
    shift
done
mkdir -p "$out"
out=$(cd "$out" && pwd)

id=run.foon
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)
export MACOSX_DEPLOYMENT_TARGET=15.0

signed=false
if [ -n "${APP_STORE_APP_IDENTITY:-}" ]; then
    : "${APP_STORE_INSTALLER_IDENTITY:?}" "${APP_STORE_PROFILE:?}" "${BUILD_NUMBER:?}"
    signed=true
fi

app="$out/foon.app"
rm -rf "$app"
frameworks="$app/Contents/Frameworks"
licenses="$app/Contents/Resources/licenses"
mkdir -p "$app/Contents/MacOS" "$frameworks" "$licenses/fonts"

binaries=()
for arch in arm64 x86_64; do
    case $arch in
        arm64) target=aarch64-apple-darwin ;;
        *) target=x86_64-apple-darwin ;;
    esac
    ffmpeg="$out/ffmpeg-$arch"
    [ -e "$ffmpeg/licenses/libraries.txt" ] || "$here/app-store-ffmpeg.sh" "$arch" "$ffmpeg"
    FOON_PRODUCTION=1 FOON_APP_STORE=1 FFMPEG_DIR="$ffmpeg" \
        RUSTFLAGS="-C link-arg=-Wl,-rpath,@executable_path/../Frameworks" \
        cargo build --release --locked -p foon --no-default-features --features app-store --target "$target" \
        --target-dir "$root/target/app-store-build" --manifest-path "$root/Cargo.toml"
    binaries+=("$root/target/app-store-build/$target/release/foon")
done
lipo -create "${binaries[@]}" -output "$app/Contents/MacOS/foon"

for library in "$out"/ffmpeg-arm64/lib/*.dylib; do
    leaf=$(basename "$library")
    [ "$(otool -D "$library" | tail -1)" = "@rpath/$leaf" ] || continue
    lipo -create "$library" "$out/ffmpeg-x86_64/lib/$leaf" -output "$frameworks/$leaf"
done

for file in "$app/Contents/MacOS/foon" "$frameworks"/*.dylib; do
    archs=" $(lipo -archs "$file") "
    [[ $archs == *" arm64 "* && $archs == *" x86_64 "* ]] || { echo "$file holds only$archs" >&2; exit 1; }
    otool -arch all -L "$file" | awk '/^\t/ {print $1}' | sort -u | while read -r library; do
        case $library in
            /usr/lib/* | /System/*) ;;
            @rpath/*) [ -e "$frameworks/${library#@rpath/}" ] || { echo "$file: $library is missing" >&2; exit 1; } ;;
            *) echo "$file links $library, outside macOS and the app" >&2; exit 1 ;;
        esac
    done
done

"$here/app-store-licenses.sh" "$app"
"$here/private-apis.sh" "$app"
# ChaCha20 is only where random numbers come from.
"$("$here/scramble-media.sh")/apple/check-encryption.sh" "$app" ChaCha20

cp -R "$out/ffmpeg-arm64/licenses/" "$licenses/"
cp "$root/docs/THIRD-PARTY.md" "$licenses/"
crates="$root/docs/THIRD-PARTY-LICENSES.txt"
if [ -f "$crates" ]; then cp "$crates" "$licenses/"; fi
cp "$root"/packaging/licenses/* "$licenses/fonts/"

icons="$root/data/icons/hicolor"
png() { echo "$icons/$1x$1/apps/run.foon.png"; }
iconset=$(mktemp -d)/foon.iconset
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
    cp "$(png $size)" "$iconset/icon_${size}x${size}.png"
done
cp "$(png 32)" "$iconset/icon_16x16@2x.png"
cp "$(png 64)" "$iconset/icon_32x32@2x.png"
cp "$(png 256)" "$iconset/icon_128x128@2x.png"
cp "$(png 512)" "$iconset/icon_256x256@2x.png"
cp "$root/data/icons/foon-1024.png" "$iconset/icon_512x512@2x.png"
iconutil -c icns "$iconset" -o "$app/Contents/Resources/foon.icns"

cat >"$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>foon</string>
    <key>CFBundleDisplayName</key><string>foon</string>
    <key>CFBundleIdentifier</key><string>$id</string>
    <key>CFBundleExecutable</key><string>foon</string>
    <key>CFBundleIconFile</key><string>foon</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleSupportedPlatforms</key><array><string>MacOSX</string></array>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>${BUILD_NUMBER:-$version}</string>
    <key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.social-networking</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSMicrophoneUsageDescription</key><string>foon sends the microphone to the computer you're in a call with.</string>
    <key>NSCameraUsageDescription</key><string>foon sends the camera to the computer you're in a call with, while the call's camera is on, and shows it to you alone when you check how you look.</string>
    <key>NSHumanReadableCopyright</key><string>© 2026 Scramble Tools LLC</string>
</dict>
</plist>
PLIST
if [ "${TESTFLIGHT_ONLY:-false}" = true ]; then
    plutil -insert TFInternalTestingOnly -bool true "$app/Contents/Info.plist"
fi
case ${OTHER_ENCRYPTION:-} in
    '') ;;
    yes) plutil -insert ITSAppUsesNonExemptEncryption -bool true "$app/Contents/Info.plist" ;;
    no) plutil -insert ITSAppUsesNonExemptEncryption -bool false "$app/Contents/Info.plist" ;;
    *) echo "app-store.sh: OTHER_ENCRYPTION is yes or no" >&2; exit 2 ;;
esac
plutil -lint "$app/Contents/Info.plist" >/dev/null

entitlements=$(mktemp -d)/foon.entitlements
cp "$here/app-store.entitlements" "$entitlements"
identity=-
if $signed; then
    identity=$APP_STORE_APP_IDENTITY
    cp "$APP_STORE_PROFILE" "$app/Contents/embedded.provisionprofile"
    profile=$(mktemp)
    security cms -D -i "$APP_STORE_PROFILE" -o "$profile"
    of() { /usr/libexec/PlistBuddy -c "Print :Entitlements:$1" "$profile"; }
    application=$(of com.apple.application-identifier)
    team=$(of com.apple.developer.team-identifier)
    [ "$application" = "$team.$id" ] || {
        echo "app-store.sh: the profile is for $application, not $team.$id" >&2
        exit 1
    }
    /usr/libexec/PlistBuddy -c "Add :com.apple.application-identifier string $application" \
        -c "Add :com.apple.developer.team-identifier string $team" "$entitlements"
else
    # Ad hoc signatures name no team, which library validation needs.
    /usr/libexec/PlistBuddy -c "Add :com.apple.security.cs.disable-library-validation bool true" "$entitlements"
fi
plutil -lint "$entitlements" >/dev/null

xattr -cr "$app"
chmod -R a+rX "$app"
sign=(--force --options runtime --sign "$identity")
$signed && sign+=(--timestamp)
for library in "$frameworks"/*.dylib; do
    codesign "${sign[@]}" "$library"
done
codesign "${sign[@]}" --entitlements "$entitlements" "$app"
codesign --verify --strict --deep "$app"

package="$out/foon-$version-app-store.pkg"
rm -f "$package"
if $signed; then
    productbuild --component "$app" /Applications --sign "$APP_STORE_INSTALLER_IDENTITY" "$package"
    pkgutil --check-signature "$package"
else
    package="$out/foon-$version-app-store-unsigned.pkg"
    productbuild --component "$app" /Applications "$package"
fi
echo "$package"
