#!/bin/bash
# Takes the Mac App Store's pictures on a screen of 2880 x 1800: macos.sh FOON MAILBOX OUT LANGUAGE..., with FOON a development build made with FOON_APP_STORE=1.
set -euo pipefail

usage="usage: macos.sh FOON MAILBOX OUT LANGUAGE..."
foon=$(realpath "${1:?$usage}")
mailbox=$(realpath "${2:?$usage}")
mkdir -p "${3:?$usage}"
out=$(cd "$3" && pwd)
shift 3
here=$(cd "$(dirname "$0")" && pwd)
. "$here/common.sh"
work=$(mktemp -d)
trap 'kill $(jobs -p) 2>/dev/null || true' EXIT
"$mailbox" --listen 127.0.0.1:8787 >"$work/mailbox.log" 2>&1 &
clang -fobjc-arc -framework AppKit -framework CoreGraphics -o "$work/screen" "$here/screen.m" -Wl,-undefined,dynamic_lookup
"$work/screen" display 2>"$work/display.log" &
sleep 8
cat "$work/display.log"

# start NAME APPEARANCE PICTURE CAMERA [OPTION...]
start() {
    local home=$work/$1
    rm -rf "$home"
    mkdir -p "$home/Library/Application Support/foon-dev" "/tmp/$1"
    settings "$1" "$2" >"$home/Library/Application Support/foon-dev/foon-dev.toml"
    HOME=$home TMPDIR=/tmp/$1 FOON_LANG=$foon_language FOON_PICTURE=$3 FOON_TEST_CAMERA=$(camera "$4") \
        "$foon" "${@:5}" >"$work/$1.log" 2>&1 &
    started=$!
}
finish() {
    kill "$@" 2>/dev/null || true
    wait "$@" 2>/dev/null || true
}
# place PID home|other X Y WIDTH HEIGHT
place() {
    local which='whose name is "foon"'
    [ "$2" = home ] || which='whose name is not "foon"'
    for _ in $(seq 20); do
        osascript >/dev/null 2>"$work/place.log" <<END && return
tell application "System Events" to tell (first process whose unix id is $1)
    set frontmost to true
    set shown to first window $which
    set position of shown to {$3, $4}
    set size of shown to {$5, $6}
    perform action "AXRaise" of shown
end tell
END
        sleep 1
    done
    cat "$work/place.log" >&2
    osascript -e "tell application \"System Events\" to get {name, position, size} of windows of (first process whose unix id is $1)" >&2 || true
    "$work/screen" windows >&2
    screencapture -x -D 1 "$out/failed-$foon_language-$2.png" || true
    failed=1
}
# shot NAME light|dark PID [the home window too]
shot() {
    sleep 2
    "$work/screen" windows | awk -v pid="$3" '$1 == pid && $3 == 0' >"$work/windows"
    [ "${4:-}" ] || sed -i '' '2,$d' "$work/windows"
    [ -s "$work/windows" ] || { echo "$1: no windows" >&2; failed=1; return 0; }
    while read -r _ window _; do screencapture -x -o -l "$window" "$work/window-$window.png"; done <"$work/windows"
    python3 "$here/desk.py" "$work" "$2" "$out/$language/$1.png"
}

failed=0
for language; do
    foon_language=$(own "$language")
    mkdir -p "$out/$language"
    start Studio light links=8,mirror self-wide.jpg
    one=$started
    sleep 8
    place "$one" home 70 60 540 780
    place "$one" other 650 235 720 437
    shot 3-links light "$one" both
    place "$one" other 100 85 1240 730
    shot 4-mirror light "$one"
    finish "$one"
    start Studio light links=8,sound,mirror self-wide.jpg
    one=$started
    sleep 8
    place "$one" other 650 235 720 437
    place "$one" home 70 60 540 780
    shot 6-sound light "$one" both
    finish "$one"
    start Studio dark links=8,colors,mirror self-wide.jpg
    one=$started
    sleep 8
    place "$one" other 650 235 720 437
    place "$one" home 70 60 540 780
    shot 5-colors dark "$one" both
    finish "$one"
    rm -f "$work/link"
    start Studio light plain self-wide.jpg --make-link "$work/link" --preview 25
    one=$started
    hears Studio 'wrote the link' 40
    start Anna light plain caller-wide.jpg --call-link "$(cat "$work/link")" --preview 25
    two=$started
    if hears Studio 'the preview runs' 40; then
        place "$one" other 161 44 1118 777
        sleep 4
        shot 2-ringing light "$one"
    else
        failed=1
    fi
    if hears Studio 'in the call with' 40; then
        place "$one" other 161 44 1118 777
        "$work/screen" hover 640 400
        "$work/screen" hover 720 780
        shot 1-call light "$one"
    else
        failed=1
    fi
    finish "$one" "$two"
done
tail -n 20 "$work"/*.log
exit "$failed"
