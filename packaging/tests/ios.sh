#!/bin/bash
# Calls between foon in an iPhone's and an iPad's simulator, both ways, through a mailbox server here.
set -euo pipefail

usage="usage: ios.sh APP MAILBOX SHOTS"
app=$(cd "${1:?$usage}" && pwd)
mailbox=$(realpath "${2:?$usage}")
mkdir -p "${3:?$usage}"
shots=$(cd "$3" && pwd)
here=$(cd "$(dirname "$0")" && pwd)
id=run.foon.dev
work=$(mktemp -d)
failed=0
fail() {
    echo "FAILED: $*" >&2
    failed=1
}
"$mailbox" --listen 127.0.0.1:8787 >"$shots/mailbox.log" 2>&1 &
mailbox=$!
trap 'kill "$mailbox" 2>/dev/null || true' EXIT

cp -R "$here/ios" "$work/ui"
xcodegen generate --quiet --spec "$work/ui/project.yml"
xcodebuild build-for-testing -quiet -project "$work/ui/Calls.xcodeproj" -scheme Calls \
    -destination "generic/platform=iOS Simulator" -derivedDataPath "$work/calls" &
building=$!

model() {
    xcrun simctl list runtimes -j | python3 -c '
import json, re, sys
name = re.compile(r"iPhone (\d+) Pro$" if sys.argv[1] == "iPhone" else r"iPad Pro 13-inch \(M(\d+)\)")
found = [r for r in json.load(sys.stdin)["runtimes"] if r["isAvailable"] and r["platform"] == "iOS"]
found.sort(key=lambda r: [int(n) for n in r["version"].split(".")])
models = [[(int(name.match(t["name"])[1]), t["identifier"]) for t in r["supportedDeviceTypes"] if name.match(t["name"])] for r in found]
print(max([m for m in models if m][-1])[1])' "$1"
}
device() {
    local device data
    device=$(xcrun simctl create "foon-$1" "$(model "$1")")
    xcrun simctl bootstatus "$device" -b >/dev/null
    xcrun simctl install "$device" "$app"
    xcrun simctl privacy "$device" grant camera "$id" >&2
    xcrun simctl privacy "$device" grant microphone "$id" >&2
    data="$(xcrun simctl get_app_container "$device" "$id" data)/Library/Application Support/foon-dev"
    mkdir -p "$data"
    cat >"$data/foon-dev.toml" <<END
from-plaa = true
call-name = "Test $1"
internet-service = "http://127.0.0.1:8787"
stun = []
END
    echo "$device"
}
wait "$building"
iphone=$(device iPhone)
ipad=$(device iPad)
# New simulators are busy at first, too busy to take a picture or open their sound.
settled=$((SECONDS + 420))
until [ "$(sysctl -n vm.loadavg | awk '{ print int($2) }')" -lt "$(sysctl -n hw.ncpu)" ] || [ "$SECONDS" -gt "$settled" ]; do sleep 5; done
echo "== load $(sysctl -n vm.loadavg) on $(sysctl -n hw.ncpu) processors"
echo "== $SECONDS s: iOS $(xcrun simctl getenv "$iphone" SIMULATOR_RUNTIME_VERSION)"

camera="testsrc2=s=640x360:r=15,realtime"
# Runs foon on a device, its words in a file of SHOTS.
foon() {
    local device=$1 said=$2
    shift 2
    SIMCTL_CHILD_FOON_TEST_CAMERA="$camera" \
        xcrun simctl launch --terminate-running-process --stdout="$shots/$said.log" --stderr="$shots/$said.log" \
        "$device" "$id" "$@" >/dev/null
}
hears() {
    local end=$((SECONDS + ${3:-30}))
    until grep -Eq "$2" "$shots/$1.log"; do
        [ "$SECONDS" -lt "$end" ] || { fail "$1 did not say $2"; return 0; }
        sleep 1
    done
}
foon "$iphone" iphone
foon "$ipad" ipad --make-link "$work/link"
hears ipad 'wrote the link' 60
sleep 3
xcrun simctl io "$ipad" screenshot "$shots/iPad-home.png" 2>/dev/null
(
    until grep -q 'in the call with' "$shots/ipad.log"; do sleep 1; done
    sleep 8
    xcrun simctl io "$ipad" screenshot "$shots/iPad-call.png" 2>/dev/null
) &
looking=$!
made() {
    python3 - "$data/foon-dev-links.json" <<'END'
import json, sys
mailbox = json.load(open(sys.argv[1]))["mailboxes"][0]
link = mailbox["links"][-1]
print(f"https://call.foon.run/{mailbox['mailbox']}.{link['id']}#{link['secret']}")
END
}
data="$(xcrun simctl get_app_container "$iphone" "$id" data)/Library/Application Support/foon-dev"
(
    until [ -e "$shots/made" ]; do sleep 1; done
    made >"$work/made"
    foon "$ipad" ipad-caller --call-link "$(cat "$work/made")" --hang-up-after 15
) &
calling=$!
echo "== $SECONDS s: both call, the iPhone first"
TEST_RUNNER_SHOTS=$shots TEST_RUNNER_CAMERA=$camera TEST_RUNNER_LINK=$(sed 's/^https:/foon:/' "$work/link") \
    xcodebuild test-without-building -project "$work/ui/Calls.xcodeproj" -scheme Calls \
    -only-testing:Calls/Calls -destination "id=$iphone" -derivedDataPath "$work/calls" >"$shots/test.log" 2>&1 || fail "the test"
grep -E "error:|Test Case.*(passed|failed)" "$shots/test.log" | cut -c1-4000 || true
kill "$looking" "$calling" 2>/dev/null || true
carried='sent [0-9]+ sound frames and [1-9][0-9]+ pictures.*, and brought [0-9]+ sound frames and [1-9][0-9]+ pictures'
hears ipad "$carried" 5
hears ipad-caller 'in the call with Test iPhone' 5
hears ipad-caller "$carried" 30
[ "$(grep -Ec "$carried" "$shots/iphone.log")" = 2 ] || fail "the iPhone did not carry both calls"

if [ "$failed" = 0 ]; then
    echo "== $SECONDS s: the iPhone's own call screen"
    SIMCTL_CHILD_FOON_CALL_SCREEN=1 foon "$iphone" iphone-screen
    sleep 8
    foon "$ipad" ipad-screen --call-link "$(made)" --hang-up-after 5
    for after in 1 5; do
        sleep "$after"
        xcrun simctl io "$iphone" screenshot "$shots/iPhone-call-screen-$after.png" 2>/dev/null
    done
    xcrun simctl spawn "$iphone" launchctl list | grep "$id" >/dev/null || fail "foon ended with the call screen"
fi

echo "== $SECONDS s: a name typed on the iPad"
foon "$ipad" ipad-typing
TEST_RUNNER_SHOTS=$shots xcodebuild test-without-building -project "$work/ui/Calls.xcodeproj" -scheme Calls \
    -only-testing:Calls/Typing -destination "id=$ipad" -derivedDataPath "$work/calls" >"$shots/typing.log" 2>&1 || fail "the test that types"
kept="$(xcrun simctl get_app_container "$ipad" "$id" data)/Library/Application Support/foon-dev/foon-dev.toml"
grep '^call-name' "$kept" || true
grep -Eq '^call-name = .*XY' "$kept" || fail "the iPad did not keep the name typed"

[ "$failed" = 0 ] || xcrun simctl spawn "$iphone" log show --last 15m --style compact --predicate \
    'process == "foon" OR process == "callservicesd" OR eventMessage CONTAINS "run.foon.dev"' >"$shots/iphone-system.log" 2>&1 || true
find "$HOME/Library/Logs/DiagnosticReports" /Library/Logs/DiagnosticReports -name '*.ips' -mmin -30 -exec cp {} "$shots/" \; 2>/dev/null || true
grep -hE 'foon:|panicked' "$shots"/i*.log | tail -n 60 || true
exit "$failed"
