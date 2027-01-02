#!/bin/bash
# Takes the App Store's iPhone and iPad pictures in simulators: ios.sh APP MAILBOX OUT LANGUAGE..., with APP from packaging/ios/bundle.sh for iphonesimulator and Apple's language codes.
set -euo pipefail

usage="usage: ios.sh APP MAILBOX OUT LANGUAGE..."
app=$(cd "${1:?$usage}" && pwd)
mailbox=$(realpath "${2:?$usage}")
mkdir -p "${3:?$usage}"
out=$(cd "$3" && pwd)
shift 3
here=$(cd "$(dirname "$0")" && pwd)
. "$here/common.sh"
id=run.foon.dev
work=$(mktemp -d)
logs=$(dirname "$out")/picture-logs
mkdir -p "$logs"
"$mailbox" --listen 127.0.0.1:8787 >"$work/mailbox.log" 2>&1 &
trap 'kill $(jobs -p) 2>/dev/null || true' EXIT

model() {
    xcrun simctl list devicetypes -j | python3 -c '
import json, re, sys
found = [(int(m[1]), t["identifier"]) for t in json.load(sys.stdin)["devicetypes"] if (m := re.fullmatch(sys.argv[1], t["name"]))]
print(max(found)[1])' "$1"
}
device() {
    local made
    made=$(xcrun simctl create "$1" "$(model "$2")")
    xcrun simctl bootstatus "$made" -b >/dev/null
    xcrun simctl install "$made" "$app"
    xcrun simctl privacy "$made" grant camera "$id" >&2
    xcrun simctl privacy "$made" grant microphone "$id" >&2
    xcrun simctl status_bar "$made" override --time 9:41 --batteryState charged --batteryLevel 100 \
        --wifiBars 3 --cellularMode active --cellularBars 4 --operatorName ''
    echo "$made"
}
# foon DEVICE LOG PICTURE CAMERA [OPTION...]
foon() {
    local device=$1 log=$logs/$2.log
    : >"$log"
    SIMCTL_CHILD_FOON_PICTURE=$3 SIMCTL_CHILD_FOON_TEST_CAMERA=$(camera "$4") SIMCTL_CHILD_FOON_LANG=$foon_language \
        xcrun simctl launch --terminate-running-process --stdout="$log" --stderr="$log" "$device" "$id" "${@:5}"
}
settle() {
    local data
    data="$(xcrun simctl get_app_container "$1" "$id" data)/Library/Application Support/foon-dev"
    xcrun simctl terminate "$1" "$id" 2>/dev/null || true
    mkdir -p "$data"
    rm -f "$data/foon-dev-links.json"
    settings "$2" "$3" >"$data/foon-dev.toml"
}
shot() {
    xcrun simctl io "$device" screenshot --mask=ignored "$work/shot.png" 2>/dev/null
    flat "$work/shot.png" "$out/$language/$kind-$1.png"
}
pictures() {
    settle "$device" Studio light
    foon "$device" one "links=$links" "$self"
    sleep 12
    shot 3-links
    foon "$device" one mirror "$self"
    sleep 10
    shot 4-mirror
    foon "$device" one sound "$self"
    sleep 8
    shot 6-sound
    settle "$device" Studio dark
    foon "$device" one colors "$self"
    sleep 8
    shot 5-colors
    for _ in 1 2 3; do
        settle "$device" Studio light
        rm -f "$work/link"
        foon "$device" one plain "$self" --make-link "$work/link" --preview 20
        for _ in $(seq 60); do
            [ -s "$work/link" ] && break
            sleep 1
        done
        if [ ! -s "$work/link" ]; then
            shot 0-no-link
            continue
        fi
        settle "$caller" Anna light
        foon "$caller" two plain "$other" --call-link "$(cat "$work/link")" --preview 20
        hears one 'the preview runs' 40 || { shot 0-no-preview; continue; }
        sleep 8
        shot 2-ringing
        hears one 'in the call with' 60 || { shot 0-no-call; continue; }
        sleep 6
        shot 1-call
        if grep "$id" >/dev/null < <(xcrun simctl spawn "$device" launchctl list); then return; fi
    done
    echo "$kind, $language: no call" >&2
    failed=1
}

failed=0
caller=$(device caller 'iPhone (\d+)')
for each in 'iphone-69|iPhone (\d+) Pro Max|tall|10' 'iphone-63|iPhone (\d+) Pro|tall|9' 'ipad-13|iPad Pro 13-inch \(M(\d+)\).*|tablet|12'; do
    IFS='|' read -r kind name shape links <<<"$each"
    self=self-tall.jpg other=caller-$shape.jpg
    device=$(device "$kind" "$name")
    for language; do
        foon_language=$(own "$language")
        mkdir -p "$out/$language"
        pictures
    done
    xcrun simctl shutdown "$device"
done
tail -n 40 "$work"/*.log "$logs"/*.log
exit "$failed"
