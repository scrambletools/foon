#!/bin/bash
# build.sh OUT TEAM IDENTITY: the trial's app and helper, signed as IDENTITY ("-" for ad hoc).
set -euo pipefail
cd "$(dirname "$0")"
out=$1 team=$2 identity=$3 group=$2.run.scramble.avb-trial
app=$out/Trial.app
flags=(-fobjc-arc -O2 -Wall -mmacosx-version-min=12.0 -arch arm64 -arch x86_64
    -framework Foundation -framework AudioVideoBridging -framework CoreAudio)
mkdir -p "$app/Contents/MacOS"
clang "${flags[@]}" -o "$app/Contents/MacOS/trial" app.m common.m
clang "${flags[@]}" -o "$out/helper" helper.m common.m
cat >"$app/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict><key>CFBundleIdentifier</key><string>run.scramble.avb-trial</string><key>CFBundleExecutable</key><string>trial</string><key>CFBundlePackageType</key><string>APPL</string><key>LSUIElement</key><true/></dict></plist>
P
groups="<key>com.apple.security.application-groups</key><array><string>$group</string></array>"
echo "<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict><key>com.apple.security.app-sandbox</key><true/><key>com.apple.security.network.client</key><true/>$groups</dict></plist>" >"$out/app.entitlements"
echo "<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict>$groups</dict></plist>" >"$out/helper.entitlements"
stamp=(--timestamp)
[ "$identity" != - ] || stamp=(--timestamp=none)
codesign -f -o runtime "${stamp[@]}" -s "$identity" --entitlements "$out/app.entitlements" "$app"
codesign -f -o runtime "${stamp[@]}" -s "$identity" -i run.scramble.avb-trial.helper --entitlements "$out/helper.entitlements" "$out/helper"
codesign --verify --strict --verbose=2 "$app" "$out/helper"
echo "$team" >"$out/team"
if [ "$identity" = - ]; then
    allowed=$out/Allowed.app
    rm -rf "$allowed"
    cp -R "$app" "$allowed"
    plutil -replace CFBundleIdentifier -string run.scramble.avb-trial.allowed "$allowed/Contents/Info.plist"
    sed 's|</dict>|<key>com.apple.security.device.audio-video-bridging</key><true/></dict>|' "$out/app.entitlements" >"$out/allowed.entitlements"
    codesign -f -o runtime --timestamp=none -s - --entitlements "$out/allowed.entitlements" "$allowed"
    codesign -d --entitlements - "$allowed"
fi
