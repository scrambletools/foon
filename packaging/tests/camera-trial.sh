#!/bin/bash
# usage: camera-trial.sh APK FOON MAILBOX SHOTS FEATURES FORMAT RATE
set -euo pipefail
apk=$1 foon=$(realpath "$2") mailbox=$(realpath "$3") shots=$4 features=$5 format=$6 rate=$7
here=$(realpath "$(dirname "$0")")
image="system-images;android-37.1;android-desktop;x86_64"
channel=3 device=desktop_medium back_camera=none gpu=software front_camera=webcam0
settings=(hw.screen=no-touch hw.keyboard=yes hw.ramSize=6144)
ffmpeg -v error -re -loop 1 -framerate "$rate" -i "$here/../store-pictures/self-wide.jpg" -vf scale=1280:720 -pix_fmt "$format" -f v4l2 /dev/video0 &
sleep 2
v4l2-ctl -d /dev/video0 --all | head -30 || true
v4l2-ctl -d /dev/video0 --list-formats-ext || true
case $8 in
    imagefile)
        ffmpeg -v error -i "$here/../store-pictures/self-wide.jpg" -vf scale=1280:720 /tmp/self.png
        front_camera=imagefile:/tmp/self.png ;;
    videofile)
        ffmpeg -v error -loop 1 -framerate 10 -t 60 -i "$here/../store-pictures/self-wide.jpg" -vf scale=1280:720 -pix_fmt yuv420p /tmp/self.mp4
        front_camera=videofile:/tmp/self.mp4 ;;
    emulated) front_camera=emulated ;;
esac
. "$here/android-setup.sh"
"$ANDROID_HOME/emulator/emulator" -help-camera-front || true
"$ANDROID_HOME/emulator/emulator" -webcam-list || true
app=run.foon
user=$("$adb" shell am get-current-user | tr -d '\r')
for permission in CAMERA RECORD_AUDIO POST_NOTIFICATIONS; do
    "$adb" shell pm grant --user "$user" $app "android.permission.$permission"
done
"$adb" shell "svc power stayon true; locksettings set-disabled true" || true
"$adb" shell am start -W --windowingMode 1 --user "$user" -n $app/run.foon.FoonActivity
language=en
for _ in $(seq 30); do
    at=$("$adb" shell 'uiautomator dump /sdcard/w.xml >/dev/null 2>&1; cat /sdcard/w.xml' | python3 "$here/android-spot.py" "$here/../../i18n/en/foon.ftl" mirror-title) && break
    sleep 1
done
"$adb" shell input tap $at
sleep 15
shot trial-camera
"$adb" logcat -d | grep -iE 'camera|mirror' | grep -v nativeloader | cut -c1-260 | tail -n 40
echo "== the provider"
pid=$("$adb" shell 'su 0 pidof android.hardware.camera.provider.ranchu || su 0 ps -A | grep -i camera.provider' | tr -d '\r')
echo "$pid"
"$adb" logcat -d | grep -E " $(echo "$pid" | grep -oE '[0-9]+' | head -1) " | cut -c1-260 | tail -n 40
# The pointer goes to the right edge, by a mouse of its own.
cat > "$work/mouse" <<'J'
{"id":1,"command":"register","name":"mouse","vid":6353,"pid":11584,"bus":"usb","configuration":[{"type":"UI_SET_EVBIT","data":["EV_KEY","EV_REL"]},{"type":"UI_SET_KEYBIT","data":["BTN_LEFT"]},{"type":"UI_SET_RELBIT","data":["REL_X","REL_Y"]}]}
{"id":1,"command":"delay","duration":2000}
{"id":1,"command":"inject","events":["EV_REL","REL_X",9000,"EV_SYN","SYN_REPORT",0]}
{"id":1,"command":"delay","duration":2000}
J
"$adb" push "$work/mouse" /data/local/tmp/mouse
"$adb" shell 'su 0 uinput /data/local/tmp/mouse' || true
sleep 3
shot trial-pointer
