#!/bin/bash
# usage: android-typing.sh APK FOON MAILBOX SHOTS DEVICE IMAGE
set -euo pipefail
apk=$1 foon=$(realpath "$2") mailbox=$(realpath "$3") shots=$4
here=$(realpath "$(dirname "$0")")
image=$6 channel=0 device=$5 back_camera=none gpu=swiftshader_indirect features= settings=(hw.keyboard=yes)
. "$here/android-setup.sh"
"$adb" shell "run-as $app mkdir -p files/.config"
"$adb" shell "run-as $app sh -c 'cat >files/.config/foon-dev.toml'" <<'END'
from-plaa = true
internet-service = "http://10.0.2.2:8787"
stun = []
END
at() {
    "$adb" shell uiautomator dump /sdcard/window.xml >/dev/null 2>&1 || true
    "$adb" shell cat /sdcard/window.xml | tr '>' '\n' | grep -E "(text|content-desc)=\"$1\"" | tail -1 |
        sed -n 's/.*bounds="\[\([0-9]*\),\([0-9]*\)\]\[\([0-9]*\),\([0-9]*\)\]".*/\1 \2 \3 \4/p'
}
press() {
    local l t r b
    read -r l t r b <<<"$(at "$1")" || true
    echo "$1 is at ${l:-nowhere} ${t:-} ${r:-} ${b:-}"
    [ -n "${l:-}" ] && "$adb" shell input tap $(((l + r) / 2)) $(((t + b) / 2))
}
ime() { "$adb" shell dumpsys input_method | tr -d '\r' | grep -E 'mInputShown|mServedView|mCurMethodId|mImeWindowVis|inputType=0x|mShowImeWithHardKeyboard|mIsInputViewShown' | head -12; }
named() { echo "name: $("$adb" shell "run-as $app cat files/.config/foon-dev.toml" | grep call-name || echo none)"; }
field() { at 'Test phone'; at 'Name in calls'; "$adb" shell cat /sdcard/window.xml | tr '>' '\n' | grep -E 'EditText' | sed 's/.*\(text="[^"]*"\).*\(bounds="[^"]*"\).*/\1 \2/'; }
"$adb" shell settings get secure show_ime_with_hard_keyboard
"$adb" shell am start -W -n "$activity"
sleep 8
press Settings
sleep 4
shot 1-settings
echo "fields: $(field)"
press 'Test phone'
sleep 4
shot 2-focused
ime
"$adb" emu event text Bob
sleep 4
shot 3-typed-by-computer
echo "fields: $(field)"
"$adb" shell input text Carl
sleep 4
shot 4-typed-by-input
echo "fields: $(field)"
"$adb" shell input keyevent KEYCODE_ENTER
sleep 3
named
echo "== the on-screen keyboard"
"$adb" shell settings put secure show_ime_with_hard_keyboard 1
"$adb" shell am force-stop "$app"
"$adb" shell am start -W -n "$activity"
sleep 8
press Settings
sleep 4
read -r l t r b <<<"$("$adb" shell uiautomator dump /sdcard/window.xml >/dev/null 2>&1; "$adb" shell cat /sdcard/window.xml | tr '>' '\n' | grep EditText | tail -1 | sed -n 's/.*bounds="\[\([0-9]*\),\([0-9]*\)\]\[\([0-9]*\),\([0-9]*\)\]".*/\1 \2 \3 \4/p')" || true
echo "field at ${l:-} ${t:-} ${r:-} ${b:-}"
[ -n "${l:-}" ] && "$adb" shell input tap $(((l + r) / 2)) $(((t + b) / 2))
sleep 5
shot 5-keyboard
ime
read -r w h <<<"$("$adb" shell wm size | tr -d '\r' | tail -1 | sed 's/.*: //; s/x/ /')"
for x in 25 45 65; do
    "$adb" shell input tap $((w * x / 100)) $((h * 78 / 100))
    sleep 1
done
sleep 3
shot 6-tapped-keys
echo "fields: $(field)"
"$adb" shell input keyevent KEYCODE_BACK
sleep 2
"$adb" shell input keyevent KEYCODE_BACK
sleep 3
named
