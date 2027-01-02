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
tries=12 slow=1 channel=0 device=pixel_7 back_camera=emulated gpu=swiftshader_indirect features= settings=()
case $kind in
    phone) size=2160x3840 density=840 links=7 ;;
    tablet-7) size=2160x3840 density=576 links=11 ;;
    tablet-10) size=4320x7680 density=864 links=16 device=pixel_tablet ;;
    laptop)
        size=7680x4800 density=960 links=8 tries=40 slow=4
        image="system-images;android-37.1;android-desktop;x86_64"
        channel=3 device=desktop_medium back_camera=none gpu=software
        features=GLDirectMem,HasSharedSlotsHostMemoryAllocator,Vulkan
        settings=(hw.screen=no-touch hw.keyboard=yes)
        ;;
esac
settings+=("hw.lcd.width=${size%x*}" "hw.lcd.height=${size#*x}" hw.lcd.density=320 hw.initialOrientation=portrait hw.ramSize=6144)
[ "$kind" != laptop ] || settings+=(hw.initialOrientation=landscape)
art=$here/../store-pictures
shape=tall self=self-wide
case $kind in
    tablet-10) shape=tablet ;;
    laptop) shape=wide ;;
esac
if [ -e /dev/video0 ]; then
    front_camera=webcam0
    ffmpeg -v error -re -loop 1 -framerate 15 -i "$art/$self.jpg" -vf scale=1280:720 -pix_fmt yuyv422 -f v4l2 /dev/video0 &
    sleep 2
fi
. "$here/android-setup.sh"
kill "$desk" 2>/dev/null || true
app=run.foon
activity=$app/run.foon.FoonActivity
sed -i 's/"Desk"/"Anna"/' "$XDG_CONFIG_HOME/foon-dev.toml"
export FOON_TEST_CAMERA="movie=$art/caller-$shape.jpg,loop=-1:1,fps=15,format=yuv420p,realtime"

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
    for _ in $(seq "$tries"); do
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
    sleep $((4 * slow))
}
# A call's pictures come late at times, so this waits until the screen has one, which takes more room than plain colors.
take_video() {
    for _ in $(seq 10); do
        take "$1"
        if [ "$(stat -c %s "$shots/$kind-$language-$1.png")" -gt 1500000 ] && { [ -z "${2:-}" ] || spot "$2" >/dev/null; }; then return; fi
        # shellcheck disable=SC2086
        [ -z "${2:-}" ] || "$adb" shell input tap $at
        sleep $((3 * slow))
    done
    fail "$language: $1 has no video"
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
    await home-link-make || return 0
    for _ in $(seq "$links"); do
        # shellcheck disable=SC2086
        "$adb" shell input tap $at
        sleep $((1 * slow))
    done
    sleep $((2 * slow))
    "$adb" shell am force-stop --user "$user" "$app"
    root "cat $files/foon-links.json" | tr -d '\r' | jq --argjson now "$(date +%s)" '
        [86400, null, 604800, 3600, null, 86400, 604800, null] as $lasting
        | .mailboxes[0].links |= (to_entries | map(.value + {previews: true,
            expires: ($lasting[.key % 8] | if . then . + $now else null end)}))' >"$work/links.json"
    jq '.mailboxes[0].links | length' "$work/links.json"
    "$adb" push "$work/links.json" /data/local/tmp/links.json >/dev/null
    root "cat /data/local/tmp/links.json >$files/foon-links.json"
    "$adb" shell am start -W --user "$user" -n "$activity" >/dev/null
    await home-link-withdraw || return 0
    bars
    sleep $((2 * slow))
    take 3-links
    press mirror-title || return 0
    sleep $((6 * slow))
    take 4-mirror
    "$adb" shell input keyevent KEYCODE_BACK
    sleep $((2 * slow))
    night yes
    press settings-title || return 0
    press settings-tab-appearance || return 0
    sleep $((2 * slow))
    take 5-colors
    "$adb" shell input keyevent KEYCODE_ESCAPE
    night no
    link=$(jq -r '.mailboxes[0] | "https://call.foon.run/\(.mailbox).\(.links[0].id)#\(.links[0].secret)"' "$work/links.json")
    desk --call-link "$link" --preview 60
    await call-accept || return 0
    sleep $((5 * slow))
    take_video 2-ringing
    press call-accept
    sleep $((7 * slow))
    # shellcheck disable=SC2086
    "$adb" shell input tap $at
    sleep $((2 * slow))
    take_video 1-call call-hang-up
    kill "$desk" 2>/dev/null || true
    wait "$desk" 2>/dev/null || true
}
for scale in window_animation_scale transition_animation_scale animator_duration_scale; do
    "$adb" shell settings put global "$scale" 0
done
for language in "$@"; do
    echo "== $SECONDS s: $language"
    pictures
done
exit "$failed"
