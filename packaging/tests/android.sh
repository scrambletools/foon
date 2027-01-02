#!/bin/bash
# Calls between foon in an emulator and foon on this computer, both ways, through a mailbox server here.
# usage: android.sh APK FOON MAILBOX SHOTS [PRODUCTION_APK]
set -euo pipefail

usage="usage: android.sh APK FOON MAILBOX SHOTS [PRODUCTION_APK]"
apk=${1:?$usage}
foon=$(realpath "${2:?$usage}")
mailbox=$(realpath "${3:?$usage}")
shots=${4:?$usage}
here=$(realpath "$(dirname "$0")")
image="system-images;android-${ANDROID_API:-35};google_apis;x86_64"
channel=0 device=pixel_7 back_camera=emulated gpu=swiftshader_indirect features= settings=()
# Android 11 on SwiftShader's OpenGL crashes the emulator now and then.
[ "${ANDROID_API:-35}" -gt 30 ] || gpu=${ANDROID_11_GPU:-host}
. "$here/android-setup.sh"
density=$("$adb" shell wm density | tr -d '\r' | sed 's/.*: //' | tail -1)
bar() {
    "$adb" shell dumpsys window | tr -d '\r' |
        sed -n "s/.*type=$1 frame=\[[0-9]*,\([0-9]*\)\]\[[0-9]*,\([0-9]*\)\].*/\1 \2/p" |
        awk '$2 > $1 { print $2 - $1; exit }'
}
# Points from the left and from under the clock, or from the bottom bar up where they are negative.
tap() {
    local y=$(($2 * density / 160))
    if [ "$2" -lt 0 ]; then y=$((height - bottom + y)); else y=$((top + y)); fi
    "$adb" shell input tap $(($1 * density / 160)) "$y"
}

"$adb" shell "run-as $app mkdir -p files/.config"
"$adb" shell "run-as $app sh -c 'cat >files/.config/foon-dev.toml'" <<'END'
from-plaa = true
internet-service = "http://10.0.2.2:8787"
stun = []
END
"$adb" shell am start -W -n "$activity"
sleep 8
height=2400
top=$(bar statusBars)
bottom=$(bar navigationBars)
echo "bars: ${top:=100} and ${bottom:=63}, density $density"
shot home

echo "== $SECONDS s: the mirror asks for the camera"
tap 320 36
choose 'While using the app'
[ "${ANDROID_API:-35}" -lt 33 ] || choose 'Allow'
sleep 6
shot mirror
"$adb" shell input keyevent KEYCODE_BACK
sleep 4
tap 376 36
sleep 2
shot settings
"$adb" shell input keyevent KEYCODE_BACK

echo "== $SECONDS s: a link calls the computer"
hears computer 'wrote the link' 60
hears computer 'connected to' 5
"$adb" shell am start -W -a android.intent.action.VIEW -d "'$(cat "$work/link")'" -n "$activity" >/dev/null
sleep 3
shot link
tap 354 132
choose 'While using the app'
hears computer 'in the call with Test phone'
sleep 12
tap 100 300
sleep 1
shot call
seen computer-call
"$adb" shell input keyevent KEYCODE_HOME
sleep 5
"$adb" shell dumpsys activity services "$app" | tr -d '\r' | grep -E 'isForeground|types' | head -3 || true
"$adb" shell dumpsys activity services "$app" | grep -q 'isForeground=true' || fail "nothing keeps the call going"
"$adb" shell cmd statusbar expand-notifications
sleep 2
shot notification
"$adb" shell cmd statusbar collapse
"$adb" shell am start -W -n "$activity" >/dev/null
sleep 4
tap 100 300
sleep 1
shot call-again
"$adb" shell input keyevent KEYCODE_BACK
sleep 8
grep -q 'the call ended' "$work/desk.log" && fail "Back ended the call"
"$adb" shell am start -W -n "$activity" >/dev/null
sleep 5
tap 100 300
sleep 1
tap 254 -52
hears computer 'the call ended'
hears phone 'the internet call sent [1-9][0-9]+ sound frames and [1-9][0-9]+ pictures.* coded by MediaCodec at [0-9]+x[0-9]+, and brought [1-9][0-9]+ sound frames and [1-9][0-9]+ pictures'
hears computer 'and brought [1-9][0-9]+ sound frames and [1-9][0-9]+ pictures'
sleep 6
shot after
kill "$desk"
wait "$desk" 2>/dev/null || true

echo "== $SECONDS s: the computer calls the phone's link"
tap 331 288
sleep 4
shot made
kept=$("$adb" shell "run-as $app cat files/.config/foon-dev-links.json" | tr -d '\r')
link=$(jq -r '.mailboxes[0] | "https://call.foon.run/\(.mailbox).\(.links[-1].id)#\(.links[-1].secret)"' <<<"$kept")
desk --call-link "$link" --hang-up-after 12
sleep 6
shot ringing
tap 266 490
rung() { sed -n '/calling the link/,$p' "$work/desk.log"; }
hears rung 'in the call with Test phone' 10
sleep 7
shot answered
seen computer-answered
lately() { tac "$work/desk.log" | sed '/calling the link/q'; }
over() {
    hears lately 'the call ended' 30
    sleep 2
    kill "$desk" 2>/dev/null || true
    wait "$desk" 2>/dev/null || true
}
over

rings() { "$adb" shell dumpsys notification --noredact | tr -d '\r' | grep 'android.title=' || true; }
front() { "$adb" shell dumpsys window | tr -d '\r' | grep mCurrentFocus | tail -1; }
rings_or_shows() { rings; front; }
closed() {
    "$adb" shell input keyevent KEYCODE_HOME
    sleep 5
    "$adb" shell am kill "$app"
    sleep 2
    if "$adb" shell pidof "$app" >/dev/null; then fail "foon is not closed"; fi
}
buttons=435
[ "${ANDROID_API:-35}" -ge 31 ] || buttons=355
echo "== $SECONDS s: the computer calls a closed foon"
hears phone "push service (wakes|gave no token)" 90
hears phone "push service wakes this phone" 1
# Google at times gives new tokens up at once, and foon then asks for others.
held() {
    sleep 3
    [ "$(phone | grep -c 'push service wakes this phone')" -gt "$(grep -c 'a phone stays asleep' "$work/mailbox.log")" ] && echo "the token holds"
}
hears held 'the token holds' 60
closed
desk --call-link "$link" --hang-up-after 12
hears rings 'title=.*Desk' 45
sleep 1
shot closed-ringing
"$adb" shell input tap 780 "$buttons"
hears lately 'in the call with Test phone' 20
sleep 6
shot closed-answered
over
hears lately 'and brought [1-9][0-9]+ sound frames and [1-9][0-9]+ pictures' 5

echo "== $SECONDS s: the computer calls a closed foon on a locked phone"
closed
"$adb" shell locksettings set-pin 1234
"$adb" shell input keyevent KEYCODE_SLEEP
sleep 5
desk --call-link "$link" --hang-up-after 12
hears rings_or_shows "title=.*Desk|mCurrentFocus.*$app" 45
sleep 10
shot locked-ringing
tap 266 490
hears lately 'in the call with Test phone' 10
sleep 5
shot locked-answered
over
sleep 6
shot locked-after
"$adb" shell input keyevent KEYCODE_WAKEUP
sleep 2
shot locked-awake
echo "in front of the lock: $(front)"
front | grep -q "$app" && fail "foon stays in front of the lock"
desk --call-link "$link" --hang-up-after 12
hears rings_or_shows "title=.*Desk|mCurrentFocus.*$app" 45
kill "$desk"
wait "$desk" 2>/dev/null || true
sleep 12
shot locked-missed
echo "in front of the lock: $(front)"
front | grep -q "$app" && fail "foon stays in front of the lock after a missed call"
"$adb" shell locksettings clear --old 1234
"$adb" shell svc power stayon true
for _ in $(seq 5); do
    "$adb" shell input keyevent KEYCODE_WAKEUP
    sleep 2
    "$adb" shell wm dismiss-keyguard
    "$adb" shell input swipe 540 1700 540 300 200
    sleep 3
    "$adb" shell dumpsys power | grep -q mWakefulness=Awake || continue
    front | grep -q NotificationShade || break
done
echo "unlocked: $(front) $("$adb" shell dumpsys power | grep -m1 mWakefulness= | tr -d '\r')"
shot unlocked

echo "== $SECONDS s: the phone declines while foon is closed"
closed
desk --call-link "$link" --hang-up-after 12
hears rings 'title=.*Desk' 45
sleep 1
"$adb" shell input tap 300 "$buttons"
hears lately 'the call ended: Declined' 10
over
sleep 5
[ -z "$(rings | grep Desk)" ] || fail "the notification stays"
"$adb" shell dumpsys activity services "$app" | grep -q RingService && fail "the service stays"
"$adb" shell am start -W -n "$activity"
sleep 4

if phone | grep -E "a call to Java|Process: $app|>>> $app"; then
    fail "the phone's log has a crash"
fi
if phone | grep -q 'Custom shader primitive is not supported'; then
    fail "foon draws in software, without the pictures"
fi
"$adb" shell pidof "$app" >/dev/null || fail "foon stopped"

if [ -n "${5:-}" ]; then
    echo "== $SECONDS s: the package for Google Play starts"
    "$adb" install "$5"
    timeout 60 "$adb" shell am start -W -n run.foon/run.foon.FoonActivity || true
    sleep 10
    shot production
    "$adb" shell pidof run.foon >/dev/null || fail "the package for Google Play stopped"
    "$adb" uninstall run.foon
fi
[ "${ANDROID_API:-35}" -ge 33 ] || exit "$failed"

echo "== $SECONDS s: pictures for the store"
kill "$desk" 2>/dev/null || true
wait "$desk" 2>/dev/null || true
"$adb" logcat -d | grep -iE 'GCM|FCM|c2dm|foon' | tail -40 || true
"$adb" shell am force-stop "$app"
"$adb" shell "run-as $app rm -f files/.config/foon-dev-links.json"
"$adb" shell "run-as $app sh -c 'cat >files/.config/foon-dev.toml'" <<'END'
from-plaa = true
call-name = "Studio"
system-accent = false
animations = false
internet-service = "http://10.0.2.2:8787"
stun = []
END
sed -i 's/"Desk"/"Office"/' "$XDG_CONFIG_HOME/foon-dev.toml"
height=1920
"$adb" shell wm size 1080x$height
"$adb" shell settings put global sysui_demo_allowed 1
demo() { "$adb" shell am broadcast -a com.android.systemui.demo "$@" >/dev/null; }
demo -e command enter
demo -e command clock -e hhmm 1000
demo -e command battery -e level 100 -e plugged false
demo -e command network -e wifi show -e level 4 -e fully true
demo -e command notifications -e visible false
"$adb" shell am start -W -n "$activity"
sleep 8
top=$(bar statusBars)
tap 331 288
sleep 4
shot store-2-link
tap 376 36
sleep 2
tap 344 82
sleep 2
shot store-3-colors
tap 163 82
sleep 2
shot store-4-sound
"$adb" shell input keyevent KEYCODE_BACK
sleep 1
kept=$("$adb" shell "run-as $app cat files/.config/foon-dev-links.json" | tr -d '\r')
link=$(jq -r '.mailboxes[0] | "https://call.foon.run/\(.mailbox).\(.links[-1].id)#\(.links[-1].secret)"' <<<"$kept")
FOON_TEST_CAMERA="movie=$here/caller.jpg,loop=-1:1,fps=15,format=yuv420p,realtime" desk --call-link "$link"
sleep 7
shot store-1-incoming-call
"$adb" shell cmd uimode night yes
sleep 5
shot store-5-dark
"$adb" shell cmd uimode night no
sleep 4
tap 266 395
sleep 12
tap 100 300
sleep 1
shot store-6-call-both
tap 159 -52
sleep 2
shot store-7-call
exit "$failed"
