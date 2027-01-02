# Sourced: starts the emulator $image on $device, and a foon and a mailbox server on this computer for it to call.
mkdir -p "$shots"
shots=$(cd "$shots" && pwd)
bin="$ANDROID_HOME/cmdline-tools/latest/bin"
adb="$ANDROID_HOME/platform-tools/adb"
app=run.foon.dev
activity=$app/run.foon.FoonActivity
export ANDROID_AVD_HOME="$HOME/.android/avd"
mkdir -p "$ANDROID_AVD_HOME"
failed=0
work=$(mktemp -d)

grep -m1 'model name' /proc/cpuinfo
printf 'y\n%.0s' {1..50} | "$bin/sdkmanager" --install emulator platform-tools >/dev/null
printf 'y\n%.0s' {1..50} | "$bin/sdkmanager" --channel="$channel" --install "$image" >/dev/null
echo no | "$bin/avdmanager" create avd --force --name foon --package "$image" --device "$device"
export DISPLAY=:97 XDG_CONFIG_HOME=$work/config XDG_DATA_HOME=$work/data XDG_RUNTIME_DIR=$work/run
mkdir -p "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"
Xvfb "$DISPLAY" -screen 0 1280x800x24 >/dev/null 2>&1 &
started=($!)
config="$ANDROID_AVD_HOME/foon.avd/config.ini"
for setting in "${settings[@]}"; do
    sed -i "/^${setting%%=*}=/d" "$config"
    echo "$setting" >>"$config"
done
window=-no-window
[ "$gpu" != host ] || window=
"$ANDROID_HOME/emulator/emulator" -avd foon $window -no-audio -no-snapshot -no-boot-anim ${features:+-feature "$features"} \
    -camera-front "${front_camera:-emulated}" -camera-back "$back_camera" -gpu "$gpu" >"$shots/emulator.txt" 2>&1 &
started+=($!)
finish() {
    timeout 20 "$adb" logcat -d >"$shots/log.txt" 2>/dev/null || true
    echo "the phone's log:"
    grep 'iced_wgpu\|wgpu_' "$shots/log.txt" | cut -c1-300 | head -n 120 || true
    grep -E 'RustStd|FATAL|DEBUG  |foon|CameraService' "$shots/log.txt" | grep -vE 'buffer underrun|Custom shader primitive' | cut -c1-600 | tail -n 200 || true
    for log in "$work"/*.log; do
        echo "$(basename "$log"):"
        grep -v 'bEnableFrameSkip' "$log" | tail -n 40 || true
        cp "$log" "$shots/"
    done
    echo "the emulator:"
    tail -n 30 "$shots/emulator.txt"
    kill "${started[@]}" 2>/dev/null || true
}
trap finish EXIT

pulseaudio --exit-idle-time=-1 -n -L "module-native-protocol-unix auth-anonymous=1" \
    -L "module-null-sink sink_name=quiet" >"$work/sound.log" 2>&1 &
started+=($!)
"$mailbox" --listen 127.0.0.1:8787 --wake-key "$work/wake.key" >"$work/mailbox.log" 2>&1 &
started+=($!)
cat >"$XDG_CONFIG_HOME/foon-dev.toml" <<END
from-plaa = true
call-name = "Desk"
tray = false
openh264 = true
microphone = "pulseaudio:quiet.monitor"
internet-service = "http://127.0.0.1:8787"
stun = []
END
desk() {
    env -u DBUS_SESSION_BUS_ADDRESS FOON_TEST_CAMERA="${FOON_TEST_CAMERA:-testsrc2=s=3840x2160:r=30,realtime}" \
        "$foon" "$@" >>"$work/desk.log" 2>&1 &
    desk=$!
    started+=("$desk")
}
sleep 5
desk --make-link "$work/link"

timeout 300 "$adb" wait-for-device
for _ in $(seq 150); do
    [ "$("$adb" shell getprop sys.boot_completed | tr -d '\r')" = 1 ] && break
    sleep 2
done
for _ in $(seq 60); do
    "$adb" shell 'mkdir -p /sdcard/Download' 2>/dev/null && break
    sleep 2
done
"$adb" logcat -G 16M
"$adb" install "$apk"
# The emulator's network sometimes stays away until its Wi-Fi starts again.
reaches() { timeout 10 "$adb" shell ping -c 1 -W 2 10.0.2.2 >/dev/null 2>&1; }
for try in $(seq 30); do
    reaches && break
    if [ $((try % 10)) = 0 ]; then
        "$adb" shell svc wifi disable
        sleep 2
        "$adb" shell svc wifi enable
    fi
    sleep 2
done
reaches || echo "the phone does not reach this computer" >&2
# Another app that hangs would cover foon with the system's question.
"$adb" shell settings put global hide_error_dialogs 1
"$adb" shell settings put global device_name "'Test phone'"

fail() {
    echo "FAILED, $SECONDS s: $1" >&2
    failed=1
}
shot() { "$adb" exec-out screencap -p >"$shots/$1.png"; }
hears() {
    for _ in $(seq "${3:-20}"); do
        if grep -qE "$2" <<<"$("$1")"; then
            echo "ok, $SECONDS s: $2"
            return
        fi
        sleep 1
    done
    shot "missing-$(tr -c 'A-Za-z0-9\n' - <<<"$2")"
    fail "$1 did not say: $2"
}
computer() { cat "$work/desk.log"; }
phone() { "$adb" logcat -d | tr -d '\r'; }
seen() {
    timeout 20 ffmpeg -v error -y -f x11grab -video_size 1280x800 -i "$DISPLAY" -frames:v 1 "$shots/$1.png" || true
}
choose() {
    local spot left top right bottom
    for _ in $(seq 15); do
        "$adb" shell uiautomator dump /sdcard/window.xml >/dev/null 2>&1 || true
        spot=$("$adb" shell cat /sdcard/window.xml | tr '>' '\n' | grep -E "text=\"$1\"" | head -1 |
            sed -n 's/.*bounds="\[\([0-9]*\),\([0-9]*\)\]\[\([0-9]*\),\([0-9]*\)\]".*/\1 \2 \3 \4/p') || true
        if [ -n "$spot" ]; then
            sleep 1
            read -r left top right bottom <<<"$spot"
            "$adb" shell input tap $(((left + right) / 2)) $(((top + bottom) / 2))
            sleep 2
            shot "chose-$(tr -c 'A-Za-z\n' - <<<"$1")-$SECONDS"
            return
        fi
        sleep 1
    done
    shot "unasked-$(tr -c 'A-Za-z\n' - <<<"$1")"
    fail "Android did not ask: $1"
}
