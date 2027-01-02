#!/bin/bash
# Takes the pictures for Google Play with the production package, in each language.
# usage: android-store.sh APK FOON MAILBOX SHOTS phone|tablet-7|tablet-10|laptop[-smaller|-half] LANGUAGE...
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
tries=12 slow=1 launch=() channel=0 device=pixel_7 back_camera=emulated gpu=swiftshader_indirect features= settings=()
base=${kind%-smaller}
base=${base%-half}
case $base in
    phone) size=2160x3840 density=840 links=7 ;;
    tablet-7) size=2160x3840 density=576 links=11 ;;
    tablet-10) size=4320x7680 density=864 links=16 slow=2 device=pixel_tablet ;;
    laptop)
        size=7680x4320 density=960 links=8 tries=30 slow=2
        image="system-images;android-37.1;android-desktop;x86_64"
        channel=3 device=desktop_medium back_camera=none gpu=software
        features=GLDirectMem,HasSharedSlotsHostMemoryAllocator,Vulkan
        launch=(--windowingMode 1)
        settings=(hw.screen=no-touch hw.keyboard=yes)
        ;;
esac
width=${size%x*} height=${size#*x}
case $kind in
    *-smaller) width=$((width * 2 / 3)) height=$((height * 2 / 3)) density=$((density * 2 / 3)) ;;
    *-half) width=$((width / 2)) height=$((height / 2)) density=$((density / 2)) ;;
esac
# Each picture of a call draws the whole screen anew, which takes seconds at the largest sizes.
rate=3
[ "$slow" = 1 ] || rate=3/2
# The emulated panel is half as large, as putting the screen together costs the most; apps draw at the full size.
settings+=("hw.lcd.width=$((width / 2))" "hw.lcd.height=$((height / 2))" hw.lcd.density=320 hw.initialOrientation=portrait hw.ramSize=6144)
[ "$base" != laptop ] || settings+=(hw.initialOrientation=landscape)
art=$here/../store-pictures
shape=tall cut=
if [ "$base" = laptop ]; then
    shape=wide cut=,crop=1920:1080
    # The desktop emulator shows no camera but its own test picture.
    front_camera=emulated
elif [ -e /dev/video0 ]; then
    front_camera=webcam0
    # An upright screen gets the left end of a wide picture.
    placed="scale=405:720,pad=1280:720:0:0:color=0xb8d2da"
    ffmpeg -v error -re -loop 1 -framerate 3 -i "$art/self-tall.jpg" -vf "$placed" -pix_fmt yuyv422 -f v4l2 /dev/video0 &
    sleep 2
fi
. "$here/android-setup.sh"
kill "$desk" 2>/dev/null || true
app=run.foon
activity=$app/run.foon.FoonActivity
sed -i 's/"Desk"/"Anna"/' "$XDG_CONFIG_HOME/foon-dev.toml"
export FOON_TEST_CAMERA="movie=$art/caller-$shape.jpg$cut,loop=-1:1,fps=$rate,format=yuv420p,realtime"

root() { "$adb" shell "su 0 sh -c '$1'"; }
root id
user=$("$adb" shell am get-current-user | tr -d '\r')
files=/data/user/$user/$app/files/.config
owner=$(root "stat -c %u /data/user/$user/$app" | tr -d '\r')
for permission in CAMERA RECORD_AUDIO POST_NOTIFICATIONS; do
    "$adb" shell pm grant --user "$user" "$app" "android.permission.$permission"
done
demo() { "$adb" shell am broadcast -a com.android.systemui.demo "$@" >/dev/null; }
bars() {
    demo -e command exit
    demo -e command enter
    demo -e command clock -e hhmm 1000
    demo -e command battery -e level 100 -e plugged false
    demo -e command network -e wifi show -e level 4 -e fully true
    demo -e command notifications -e visible false
    demo -e command status -e volume hide -e bluetooth hide -e location hide -e alarm hide -e mute hide
}
"$adb" shell "wm density $density; wm size ${width}x$height"
"$adb" shell "svc power stayon true; settings put system screen_off_timeout 86400000; locksettings set-disabled true" || true
"$adb" shell settings put global sysui_demo_allowed 1
sleep 5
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
# Whether a picture shows a camera: foon itself is grey.
colorful() {
    ffmpeg -v error -i "$shots/$kind-$language-$1.png" \
        -vf 'scale=96:-2,format=yuv444p,signalstats,metadata=print:key=lavfi.signalstats.SATAVG:file=-' -f null - |
        awk -F= '/SATAVG/ { found = $2 > 8 } END { exit !found }'
}
ends() {
    kill "$desk" 2>/dev/null || true
    wait "$desk" 2>/dev/null || true
}
# A stuck window comes back with foon started anew.
again() {
    ends
    "$adb" shell am force-stop --user "$user" "$app"
    sleep $((2 * slow))
    "$adb" shell am start -W "${launch[@]}" --user "$user" -n "$activity" >/dev/null
    await home-link-make || true
}
ringing() {
    for _ in 1 2 3 4; do
        desk --call-link "$link" --preview 60
        if await call-accept; then
            aside
            sleep $((3 * slow))
            for _ in 1 2 3; do
                take 2-ringing
                if colorful 2-ringing; then
                    ends
                    return
                fi
                sleep 2
            done
        fi
        again
    done
    fail "$language: no picture while it rings"
}
call() {
    for _ in 1 2 3; do
        off=
        desk --call-link "$link"
        if press call-accept; then
            sleep $((6 * slow))
            aside
            for try in $(seq 10); do
                "$adb" shell input tap $((width / 2)) $((height / 3))
                if [ "$base" = laptop ] && [ -z "$off" ]; then
                    at=$(spot call-camera) || continue
                    off=1
                    # shellcheck disable=SC2086
                    "$adb" shell input tap $at
                    sleep $((6 * slow))
                    "$adb" shell input tap $((width / 2)) $((height / 3))
                fi
                sleep $((3 * slow))
                take 1-call
                if [ "$try" -gt 2 ] && colorful 1-call; then
                    ends
                    return
                fi
            done
        fi
        again
    done
    fail "$language: no picture in the call"
}
mirror() {
    for _ in 1 2 3; do
        again
        press mirror-title || continue
        sleep $((8 * slow))
        settled 4-mirror
        ! colorful 4-mirror || return 0
        "$adb" logcat -d -t 4000 | grep -iE 'camera|webcam' | cut -c1-240 | tail -n 40 || true
    done
    fail "$language: no picture in the mirror"
}
take() { shot "$kind-$language-$1"; }
# Moves the pointer to the screen's right edge.
aside() {
    [ "$base" = laptop ] || return 0
    cat >"$work/mouse" <<'END'
{"id":1,"command":"register","name":"mouse","vid":6353,"pid":11584,"bus":"usb","configuration":[{"type":"UI_SET_EVBIT","data":["EV_KEY","EV_REL"]},{"type":"UI_SET_KEYBIT","data":["BTN_LEFT"]},{"type":"UI_SET_RELBIT","data":["REL_X","REL_Y"]}]}
{"id":1,"command":"delay","duration":2000}
{"id":1,"command":"inject","events":["EV_REL","REL_X",9000,"EV_SYN","SYN_REPORT",0]}
{"id":1,"command":"delay","duration":2000}
END
    "$adb" push "$work/mouse" /data/local/tmp/mouse >/dev/null
    root "uinput /data/local/tmp/mouse" || true
}
# Opens Settings at a tab, and waits for a text there.
tab() {
    press settings-title || return 1
    for _ in 1 2 3 4; do
        press "settings-tab-$1" || return 1
        sleep $((4 * slow))
        ! spot "$2" >/dev/null || return 0
    done
    fail "$language: the tab $1 did not open"
}
settled() {
    bars
    aside
    sleep $((5 * slow))
    take "$1"
}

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
    "$adb" shell am start -W "${launch[@]}" --user "$user" -n "$activity" >/dev/null
    await home-link-make || return 0
    bars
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
    "$adb" shell am start -W "${launch[@]}" --user "$user" -n "$activity" >/dev/null
    await home-link-withdraw || return 0
    settled 3-links
    [ "$base" = laptop ] || mirror
    night yes
    again
    tab appearance settings-colors || return 0
    settled 5-colors
    night no
    again
    tab sound settings-ring-volume || return 0
    settled 6-sound
    link=$(jq -r '.mailboxes[0] | "https://call.foon.run/\(.mailbox).\(.links[0].id)#\(.links[0].secret)"' "$work/links.json")
    again
    ringing
    again
    call
}
for scale in window_animation_scale transition_animation_scale animator_duration_scale; do
    "$adb" shell settings put global "$scale" 0
done
for language in "$@"; do
    echo "== $SECONDS s: $language"
    pictures
done
exit "$failed"
