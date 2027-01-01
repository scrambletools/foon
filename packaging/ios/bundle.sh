#!/bin/bash
# bundle.sh iphoneos|iphonesimulator FFMPEG [--out DIR]: foon.app, a device's unsigned.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
usage="usage: bundle.sh iphoneos|iphonesimulator FFMPEG [--out DIR]"
sdk=${1:?$usage}
ffmpeg=$(cd "${2:?$usage}" && pwd)
shift 2
out="$root/target/ios"
if [ "${1:-}" = --out ]; then out=$2; fi
minimum=17.0
media=$("$root/packaging/macos/scramble-media.sh")
case $sdk in
    iphoneos) target=aarch64-apple-ios; platform=iPhoneOS ;;
    iphonesimulator) target=aarch64-apple-ios-sim; platform=iPhoneSimulator ;;
    *) echo "bundle.sh: no SDK called $sdk" >&2; exit 2 ;;
esac

version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)
if [ -n "${FOON_PRODUCTION:-}" ]; then
    name=foon; id=run.foon
else
    name=foon-dev; id=run.foon.dev
fi

path=$(xcrun --sdk "$sdk" --show-sdk-path)
export IPHONEOS_DEPLOYMENT_TARGET=$minimum FFMPEG_DIR="$ffmpeg"
export "BINDGEN_EXTRA_CLANG_ARGS_${target//-/_}=-isysroot $path"
flags="-L$ffmpeg/lib"
for library in bz2 c++ iconv opus z; do flags="$flags -l$library"; done
for framework in AudioToolbox CoreMedia CoreVideo Security VideoToolbox; do
    flags="$flags -framework $framework"
done
arguments=
for flag in $flags; do arguments="$arguments -C link-arg=$flag"; done
export "CARGO_TARGET_$(tr 'a-z-' 'A-Z_' <<<"$target")_RUSTFLAGS=${arguments# }"
cargo build --release --locked -p foon --bin foon --no-default-features --manifest-path "$root/Cargo.toml" --target "$target"

app="$out/$sdk/$name.app"
rm -rf "$app"
mkdir -p "$app/licenses/fonts" "$app/licenses/ffmpeg"
cp "$root/target/$target/release/foon" "$app/foon"
cp "$root/LICENSE" "$root/docs/THIRD-PARTY.md" "$root/docs/THIRD-PARTY-LICENSES.txt" "$app/licenses/"
cp "$root"/packaging/licenses/* "$app/licenses/fonts/"
cp "$root"/packaging/ios/OFL-*.txt "$app/licenses/fonts/"
cp "$ffmpeg"/licenses/* "$ffmpeg/options.txt" "$app/licenses/ffmpeg/"
cat >"$app/licenses/libraries.txt" <<TEXT
foon carries FFmpeg under the GNU LGPL 2.1 or later, and Opus under its BSD
license. scramble-media's apple/ffmpeg.sh built them from these sources, FFmpeg
with the changes in ffmpeg/ffmpeg.patch, which have it use Apple's encryption:

FFmpeg: https://ffmpeg.org/releases/ffmpeg-$(cat "$ffmpeg/version.txt").tar.xz
Opus: https://github.com/xiph/opus/archive/$(sed -n 's/^opus_commit=//p' "$media/apple/ffmpeg.sh").tar.gz
foon, which can be built with another FFmpeg: https://github.com/scrambletools/foon
TEXT

# iOS has Chinese and emoji only in font formats foon's text library can't draw.
fonts="$root/target/fonts"
mkdir -p "$app/fonts" "$fonts"
while read -r sum address; do
    font=$(basename "$address")
    [ -f "$fonts/$font" ] || curl -sSLf --retry 3 --retry-all-errors -o "$fonts/$font" \
        "https://raw.githubusercontent.com/$address"
    echo "$sum  $fonts/$font" | shasum -a 256 -c - >/dev/null || {
        echo "bundle.sh: $font is not the release" >&2
        rm -f "$fonts/$font"
        exit 1
    }
    cp "$fonts/$font" "$app/fonts/"
done <<END
faa6c9df652116dde789d351359f3d7e5d2285a2b2a1f04a2d7244df706d5ea9 notofonts/noto-cjk/Sans2.004/Sans/SubsetOTF/SC/NotoSansSC-Regular.otf
5bab0cb3c1cf89dde07c4a95a4054b195afbcfe784d69d75c340780712237537 notofonts/noto-cjk/Sans2.004/Sans/SubsetOTF/TC/NotoSansTC-Regular.otf
15671215ab769fdc7162a045d56fd7d7e477c51b04e6b3c761d914d8fdd6cc44 googlefonts/noto-emoji/v2026-09-24-unicode18_0/2D/fonts/NotoColorEmoji.ttf
END

# The App Store refuses an icon with transparency.
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
icon="$work/Assets.xcassets/AppIcon.appiconset"
mkdir -p "$icon"
sips -s format jpeg -s formatOptions best "$root/data/icons/foon-1024.png" --out "$work/icon.jpg" >/dev/null
sips -s format png "$work/icon.jpg" --out "$icon/icon.png" >/dev/null
echo '{"info":{"author":"xcode","version":1}}' >"$work/Assets.xcassets/Contents.json"
cat >"$icon/Contents.json" <<'JSON'
{
  "images": [{"filename": "icon.png", "idiom": "universal", "platform": "ios", "size": "1024x1024"}],
  "info": {"author": "xcode", "version": 1}
}
JSON
xcrun actool "$work/Assets.xcassets" --compile "$app" --platform "$sdk" \
    --minimum-deployment-target "$minimum" --target-device iphone --target-device ipad \
    --app-icon AppIcon --output-partial-info-plist "$work/icon.plist" >"$work/actool.log" ||
    { cat "$work/actool.log" >&2; exit 1; }

cp "$root/packaging/ios/PrivacyInfo.xcprivacy" "$app/"
cat >"$app/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>$name</string>
    <key>CFBundleDisplayName</key><string>$name</string>
    <key>CFBundleIdentifier</key><string>$id</string>
    <key>CFBundleExecutable</key><string>foon</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>CFBundleShortVersionString</key><string>$version</string>
    <key>CFBundleVersion</key><string>${FOON_BUILD:-$version}</string>
    <key>CFBundleSupportedPlatforms</key><array><string>$platform</string></array>
    <key>MinimumOSVersion</key><string>$minimum</string>
    <key>LSRequiresIPhoneOS</key><true/>
    <key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
    <key>UIRequiredDeviceCapabilities</key><array><string>arm64</string><string>metal</string></array>
    <key>UILaunchScreen</key><dict/>
    <key>UIApplicationSupportsIndirectInputEvents</key><true/>
    <key>UISupportedInterfaceOrientations</key>
    <array>
        <string>UIInterfaceOrientationPortrait</string>
        <string>UIInterfaceOrientationLandscapeLeft</string>
        <string>UIInterfaceOrientationLandscapeRight</string>
    </array>
    <key>UISupportedInterfaceOrientations~ipad</key>
    <array>
        <string>UIInterfaceOrientationPortrait</string>
        <string>UIInterfaceOrientationPortraitUpsideDown</string>
        <string>UIInterfaceOrientationLandscapeLeft</string>
        <string>UIInterfaceOrientationLandscapeRight</string>
    </array>
    <key>UIBackgroundModes</key><array><string>audio</string><string>voip</string></array>
    <key>NSMicrophoneUsageDescription</key><string>foon sends the microphone to whoever you're in a call with.</string>
    <key>NSCameraUsageDescription</key><string>foon sends the camera to whoever you're in a call with, while the call's camera is on, and shows it to you alone when you check how you look.</string>
    <key>NSLocalNetworkUsageDescription</key><string>A call with someone on your own network goes straight to them.</string>
    <key>NSHumanReadableCopyright</key><string>Copyright © 2026 Scramble Tools LLC</string>
    <key>UIApplicationSceneManifest</key>
    <dict>
        <key>UIApplicationSupportsMultipleScenes</key><false/>
        <key>UISceneConfigurations</key>
        <dict>
            <key>UIWindowSceneSessionRoleApplication</key>
            <array>
                <dict>
                    <key>UISceneConfigurationName</key><string>foon</string>
                    <key>UISceneDelegateClassName</key><string>ScrambleScene</string>
                </dict>
            </array>
        </dict>
    </dict>
    <key>CFBundleURLTypes</key>
    <array>
        <dict>
            <key>CFBundleURLName</key><string>$id</string>
            <key>CFBundleURLSchemes</key><array><string>foon</string></array>
        </dict>
    </array>
</dict>
</plist>
PLIST
/usr/libexec/PlistBuddy -c "Merge $work/icon.plist" "$app/Info.plist"
# ChaCha20 is only where random numbers come from.
"$media/apple/check-encryption.sh" "$app" ChaCha20
info() { plutil -replace "$1" -string "$2" "$app/Info.plist"; }
info DTPlatformName "$sdk"
info DTSDKName "$sdk$(xcrun --sdk "$sdk" --show-sdk-version)"
info DTPlatformVersion "$(xcrun --sdk "$sdk" --show-sdk-version)"
info DTSDKBuild "$(xcrun --sdk "$sdk" --show-sdk-build-version)"
info DTPlatformBuild "$(xcrun --sdk "$sdk" --show-sdk-build-version)"
info DTXcodeBuild "$(xcodebuild -version | awk '/^Build version/ {print $3}')"
info DTXcode "$(xcodebuild -version | awk '/^Xcode/ {split($2, v, "."); printf "%02d%d%d", v[1], v[2], v[3]}')"
plutil -convert binary1 "$app/Info.plist"

if [ "$sdk" = iphonesimulator ]; then
    codesign --force --sign - "$app"
fi
echo "$app"
