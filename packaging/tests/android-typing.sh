#!/bin/bash
# Types into foon's fields with a computer's keyboard and with the one on the screen.
# usage: android-typing.sh APK FOON MAILBOX SHOTS DEVICE
set -euo pipefail

usage="usage: android-typing.sh APK FOON MAILBOX SHOTS DEVICE"
apk=${1:?$usage}
foon=$(realpath "${2:?$usage}")
mailbox=$(realpath "${3:?$usage}")
shots=${4:?$usage}
here=$(realpath "$(dirname "$0")")
image="system-images;android-35;google_apis;x86_64"
channel=0 device=${5:?$usage} back_camera=none gpu=swiftshader_indirect features= settings=(hw.keyboard=yes)
. "$here/android-setup.sh"

"$adb" shell "run-as $app mkdir -p files/.config"
printf 'from-plaa = true\ninternet-service = "http://10.0.2.2:8787"\nstun = []\n' |
    "$adb" shell "run-as $app sh -c 'cat >files/.config/foon-dev.toml'"
keys=$("$adb" shell su 0 getevent -p | tr -d '\r' | grep -B1 'name: *"qwerty2"' | sed -n 's/^add device.*: //p')
echo "the keyboard is ${keys:?not there}"
read -r width height <<<"$("$adb" shell wm size | tr -d '\r' | tail -1 | sed 's/.*: //; s/x/ /')"

strike() {
    local code
    for code in "$@"; do
        "$adb" shell "su 0 sh -c 'sendevent $keys 1 $code 1; sendevent $keys 0 0 0; sendevent $keys 1 $code 0; sendevent $keys 0 0 0'"
        sleep 0.3
    done
}
screen() { "$adb" shell 'rm -f /sdcard/window.xml; uiautomator dump /sdcard/window.xml >/dev/null 2>&1; cat /sdcard/window.xml' | tr -d '\r' | tr '>' '\n'; }
# The last of what reads so, as the dialog is over home.
press() {
    local left top right bottom
    for _ in 1 2 3 4 5; do
        read -r left top right bottom <<<"$(screen | grep -E "$1" | tail -1 |
            sed -n 's/.*bounds="\[\([0-9]*\),\([0-9]*\)\]\[\([0-9]*\),\([0-9]*\)\]".*/\1 \2 \3 \4/p')" || true
        [ -z "$left" ] || break
        sleep 2
    done
    if [ -z "$left" ]; then fail "nothing on the screen is $1"; return; fi
    "$adb" shell input tap $(((left + right) / 2)) $(((top + bottom) / 2))
}
start() {
    "$adb" shell am force-stop "$app"
    "$adb" shell am start -W -n "$activity" >/dev/null
    sleep 5
}
named() {
    local name
    name=$("$adb" shell "run-as $app cat files/.config/foon-dev.toml" | tr -d '\r' | sed -n 's/^call-name = "\(.*\)"/\1/p')
    if [[ ${name,,} =~ ^$1$ ]]; then echo "ok, $SECONDS s: the name is $name"; else fail "the name is ${name:-empty}, not $1"; fi
}
for shown in 0 1; do
    echo "== $SECONDS s: a computer's keyboard, with the one on the screen $shown"
    "$adb" shell settings put secure show_ime_with_hard_keyboard "$shown"
    "$adb" shell "run-as $app sed -i /^call-name/d files/.config/foon-dev.toml"
    start
    press 'content-desc="Settings"'
    sleep 4
    shot "typing-$shown-settings"
    press 'class="android.widget.EditText"'
    sleep 5
    shot "typing-$shown-field"
    strike 48 24 48
    sleep 3
    shot "typing-$shown-typed"
    strike 28
    sleep 3
    named bob
done

echo "== $SECONDS s: the keyboard on the screen"
"$adb" shell "run-as $app sed -i /^call-name/d files/.config/foon-dev.toml"
start
press 'content-desc="Settings"'
sleep 4
press 'class="android.widget.EditText"'
sleep 5
for across in 25 45 65; do
    "$adb" shell input tap $((width * across / 100)) $((height * 78 / 100))
    sleep 1
done
sleep 3
shot typing-screen
"$adb" shell input keyevent KEYCODE_ENTER
sleep 3
named '[a-z]{3}'

echo "== $SECONDS s: the link's field"
start
press 'class="android.widget.EditText"'
sleep 5
strike 48 24 48
sleep 3
shot typing-link
screen | grep EditText | grep -i 'text="bob"' >/dev/null || fail "the link's field stays empty"
echo "== the same keys in Android's Settings"
"$adb" shell am start -W -a android.settings.SETTINGS >/dev/null; sleep 5
press 'Search settings|Search Settings'; sleep 5
strike 48 24 48; sleep 3; shot control
screen | grep EditText || true
"$adb" logcat -d | tr -d '\r' | grep -a 'kbd' | tail -400 || true
exit "$failed"
