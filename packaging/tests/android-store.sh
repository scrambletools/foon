#!/bin/bash
# Takes the pictures for Google Play with the production package, in each language.
# usage: android-store.sh APK FOON MAILBOX SHOTS phone|tablet-7|tablet-10|laptop LANGUAGE...
set -euo pipefail

usage="usage: android-store.sh APK FOON MAILBOX SHOTS phone|tablet-7|tablet-10|laptop LANGUAGE..."
apk=${1:?$usage}
foon=$(realpath "${2:?$usage}")
mailbox=$(realpath "${3:?$usage}")
shots=${4:?$usage}
kind=${5:?$usage}
shift 5
here=$(realpath "$(dirname "$0")")
image="system-images;android-35;google_apis;x86_64"
channel=0 device=pixel_7 back_camera=emulated gpu=swiftshader_indirect features= settings=()
case $kind in
    phone) size=2160x3840 density=840 ;;
    tablet-7) size=2160x3840 density=576 ;;
    tablet-10) size=4320x7680 density=864 device=pixel_tablet ;;
    laptop)
        size=7680x4800 density=960
        image="system-images;android-37.1;android-desktop;x86_64"
        channel=3 device=desktop_medium back_camera=none gpu=software
        features=GLDirectMem,HasSharedSlotsHostMemoryAllocator,Vulkan
        settings=(hw.screen=no-touch hw.keyboard=yes)
        ;;
esac
settings+=("hw.lcd.width=${size%x*}" "hw.lcd.height=${size#*x}" hw.lcd.density=320 hw.initialOrientation=portrait hw.ramSize=6144)
[ "$kind" != laptop ] || settings+=(hw.initialOrientation=landscape)
. "$here/android-setup.sh"
kill "$desk" 2>/dev/null || true
app=run.foon
activity=$app/run.foon.FoonActivity
sed -i 's/"Desk"/"Anna"/' "$XDG_CONFIG_HOME/foon-dev.toml"
export FOON_TEST_CAMERA="movie=$here/caller.jpg,loop=-1:1,fps=15,format=yuv420p,realtime"

root() { "$adb" shell "su 0 sh -c '$1'"; }
root id
user=$("$adb" shell am get-current-user | tr -d '\r')
files=/data/user/$user/$app/files/.config
owner=$(root "stat -c %u /data/user/$user/$app" | tr -d '\r')
for permission in CAMERA RECORD_AUDIO POST_NOTIFICATIONS; do
    "$adb" shell pm grant --user "$user" "$app" "android.permission.$permission"
done
"$adb" shell wm size "$size"
"$adb" shell wm density "$density"
"$adb" shell settings put global sysui_demo_allowed 1
sleep 5
demo() { "$adb" shell am broadcast -a com.android.systemui.demo "$@" >/dev/null; }
bars() {
    demo -e command enter
    demo -e command clock -e hhmm 1000
    demo -e command battery -e level 100 -e plugged false
    demo -e command network -e wifi show -e level 4 -e fully true
    demo -e command notifications -e visible false
    demo -e command status -e volume hide -e bluetooth hide -e location hide -e alarm hide -e mute hide
}
spot() {
    "$adb" shell 'rm -f /sdcard/window.xml; uiautomator dump /sdcard/window.xml >/dev/null 2>&1; cat /sdcard/window.xml' 2>/dev/null |
        python3 "$here/android-spot.py" "$here/../../i18n/$language/foon.ftl" "$@"
}
await() {
    for _ in $(seq 12); do
        at=$(spot "$1") && return
        sleep 1
    done
    shot "$kind-$language-missing-$1"
    fail "$language: $1 is not on the screen"
    return 1
}
press() {
    await "$1" || return 1
    # shellcheck disable=SC2086
    "$adb" shell input tap $at
}
night() {
    "$adb" shell cmd uimode night "$1" >/dev/null
    sleep 4
}
take() { shot "$kind-$language-$1"; }

pictures() {
    "$adb" shell am force-stop --user "$user" "$app"
    root "setprop persist.sys.locale $language; mkdir -p $files; rm -f $files/foon-links.json"
    "$adb" shell "su 0 sh -c 'cat >$files/foon.toml'" <<'END'
from-plaa = true
call-name = "Ben"
appearance = "system"
system-accent = false
accent-color = "#757575"
overlay = true
overlay-delay = 10.0
animations = false
internet-service = "http://10.0.2.2:8787"
stun = []
END
    root "chown -R $owner:$owner /data/user/$user/$app/files; restorecon -R /data/user/$user/$app/files"
    night no
    "$adb" shell am start -W --user "$user" -n "$activity" >/dev/null
    press home-link-make || return 0
    await home-link-withdraw || return 0
    bars
    sleep 2
    take 2-link
    night yes
    take 5-dark
    night no
    press settings-title || return 0
    press settings-tab-appearance || return 0
    sleep 2
    take 4-colors
    "$adb" shell input keyevent KEYCODE_ESCAPE
    sleep 2
    link=$(root "cat $files/foon-links.json" | tr -d '\r' | jq -r '.mailboxes[0] | "https://call.foon.run/\(.mailbox).\(.links[-1].id)#\(.links[-1].secret)"')
    desk --call-link "$link"
    await call-accept || return 0
    sleep 2
    take 3-ringing
    press call-accept
    sleep 9
    # shellcheck disable=SC2086
    "$adb" shell input tap $at
    press call-camera || true
    sleep 2
    take 1-call
    kill "$desk" 2>/dev/null || true
    wait "$desk" 2>/dev/null || true
}
for language in "$@"; do
    echo "== $SECONDS s: $language"
    pictures
done
exit "$failed"
