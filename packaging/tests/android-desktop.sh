#!/bin/bash
# foon on a desktop-size Android with a mouse, a keyboard, resizable windows, no touchscreen and no back camera.
# usage: android-desktop.sh APK FOON MAILBOX SHOTS
set -euo pipefail

usage="usage: android-desktop.sh APK FOON MAILBOX SHOTS"
apk=${1:?$usage}
foon=$(realpath "${2:?$usage}")
mailbox=$(realpath "${3:?$usage}")
shots=${4:?$usage}
here=$(realpath "$(dirname "$0")")
image="system-images;android-37.1;android-desktop;x86_64"
channel=3 device=desktop_medium back_camera=none gpu=software
# Without these the emulator cannot draw a mouse pointer, and Android 17 stops.
features=GLDirectMem,HasSharedSlotsHostMemoryAllocator,Vulkan
settings=(hw.screen=no-touch hw.keyboard=yes)
. "$here/android-setup.sh"

grep -E 'hw.(screen|keyboard|lcd|camera|touch)' "$ANDROID_AVD_HOME/foon.avd/config.ini" || true
"$adb" shell pm list features | tr -d '\r' | grep -E 'touch|camera|freeform|type.pc|mouse' || true
"$adb" shell wm size
"$adb" shell wm density
user=$("$adb" shell am get-current-user | tr -d '\r')
"$adb" shell "run-as $app --user $user mkdir -p files/.config"
"$adb" shell "run-as $app --user $user sh -c 'cat >files/.config/foon-dev.toml'" <<'END'
from-plaa = true
internet-service = "http://10.0.2.2:8787"
stun = []
END
frame() {
    "$adb" shell dumpsys window windows | tr -d '\r' | grep -A40 "Window{.*$app/" |
        grep -m1 -oE ' frame=\[-?[0-9]+,-?[0-9]+\]\[[0-9]+,[0-9]+\]' | tr -c '0-9\n-' ' '
}
"$adb" shell am start -W -n "$activity"
sleep 10
echo "foon's window: $(frame)"
shot desktop-home

density=$("$adb" shell wm density | tr -d '\r' | sed 's/.*: //' | tail -1)
# From the window's top, and from its left or, below 0, its right.
click() {
    local left top right across=$(($1 * density / 160))
    read -r left top right _ <<<"$(frame)"
    [ "$across" -lt 0 ] && across=$((right - left + across))
    "$adb" shell input mouse tap $((left + across)) $((top + $2 * density / 160))
}
reads() {
    "$adb" shell uiautomator dump /sdcard/window.xml >/dev/null 2>&1 || true
    "$adb" shell cat /sdcard/window.xml | grep -oE '(text|content-desc)="[^"]+"' | sort -u | tr '\n' ' '
    echo
}

echo "== $SECONDS s: Settings and the mirror, which Escape closes"
click -36 84
sleep 3
shot desktop-settings
echo "Settings read: $(reads)"
"$adb" shell input keyboard keyevent KEYCODE_ESCAPE
sleep 2
shot desktop-settings-closed
click -76 84
choose 'While using the app'
choose Allow
sleep 6
shot desktop-mirror
echo "the mirror reads: $(reads)"
"$adb" shell input keyboard keyevent KEYCODE_ESCAPE
sleep 3
shot desktop-mirror-closed
echo "home reads: $(reads)"

echo "== $SECONDS s: the window takes other sizes"
task=$("$adb" shell am stack list | tr -d '\r' | sed -n "s/.*taskId=\([0-9]*\): $app.*/\1/p" | head -1)
echo "task ${task:=none}"
for size in "100 100 1300 900" "100 100 700 900" "50 60 1700 700"; do
    # shellcheck disable=SC2086
    "$adb" shell am task resize "$task" $size || true
    sleep 4
    echo "asked for $size, foon's window: $(frame)"
    shot "desktop-size-$(tr ' ' - <<<"$size")"
done

echo "== $SECONDS s: a link goes in by mouse and keyboard, and calls the computer"
hears computer 'wrote the link' 60
hears computer 'connected to' 5
"$adb" shell input keyboard keyevent KEYCODE_TAB
sleep 1
shot desktop-tab
"$adb" shell am start -W -a android.intent.action.VIEW -d "'$(cat "$work/link")'" -n "$activity" >/dev/null
sleep 3
shot desktop-link
click 120 179
"$adb" shell input keyboard keyevent KEYCODE_ENTER
sleep 2
shot desktop-entered
choose 'While using the app'
hears computer 'in the call with'
sleep 10
shot desktop-call
click 60 80
sleep 2
shot desktop-call-buttons
"$adb" shell am task resize "$task" 200 100 1000 850 || true
sleep 4
shot desktop-call-smaller
sleep 15
shot desktop-call-smaller-later
seen desktop-computer
kill "$desk"
wait "$desk" 2>/dev/null || true
hears phone 'the internet call sent [1-9][0-9]+ sound frames and [1-9][0-9]+ pictures.* and brought [1-9][0-9]+ sound frames and [1-9][0-9]+ pictures'
sleep 3
shot desktop-after

if phone | grep -E "a call to Java|Process: $app|>>> $app"; then
    fail "the phone's log has a crash"
fi
"$adb" shell pidof "$app" >/dev/null || fail "foon stopped"
exit "$failed"
