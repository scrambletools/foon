#!/bin/bash
set -uo pipefail
app=$1
out=$2
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"
desk=$RUNNER_TEMP/desk
clang -fobjc-arc -framework AppKit -framework CoreGraphics -o "$desk" "$here/desk.m" -Wl,-undefined,dynamic_lookup || exit 1
"$desk" display 2>"$out/display.log" &
screen=$!
sleep 8
cat "$out/display.log"

shot() { sleep "${2:-2}"; screencapture -x -D 1 "$out/$1.png"; sips -g pixelWidth -g pixelHeight "$out/$1.png" | tail -2 | tr -d '\n'; echo " $1"; }
place() {
  osascript -e "tell application \"System Events\" to tell (first process whose unix id is $1)" \
    -e 'set frontmost to true' -e "set position of window 1 to {$2, $3}" \
    -e "set size of window 1 to {$4, $5}" -e 'end tell'
}
look() {
  defaults write com.apple.dock autohide -bool true
  osascript -e "tell application \"System Events\" to tell appearance preferences to set dark mode to $([ "$1" = dark ] && echo true || echo false)"
  "$desk" paint "$RUNNER_TEMP/$1.png" "$1"
  "$desk" wallpaper "$RUNNER_TEMP/$1.png"
}
start() {
  local home=$RUNNER_TEMP/$1
  mkdir -p "$home/Library/Application Support/foon" "$home/tmp"
  printf 'call-name = "%s"\nappearance = "system"\nsystem-accent = false\nanimations = false\n' "$2" \
    >"$home/Library/Application Support/foon/foon.toml"
  HOME=$home TMPDIR=$home/tmp "$app/Contents/MacOS/foon" >"$out/$1.log" 2>&1 &
  started=$!
}

front() { osascript -e "tell application \"System Events\" to set frontmost of (first process whose unix id is $1) to true"; }
at() { "$desk" "$1" $((430 + $2)) $((110 + $3)); }
away() { "$desk" hover 1270 790; }

look light
killall Dock
start two Office
two=$started
sleep 6
place "$two" 1400 100 420 580
start one Studio
one=$started
sleep 10
place "$one" 430 110 420 580
at click 336 308
sleep 4
at click 319 368
sleep 1
away
shot 1-home 4
at click 384 64
sleep 2
at click 169 149
away
shot 2-sound 3
at click 330 149
away
shot 2-appearance 3
look dark
shot 3-dark 5
look light
sleep 3
at click 352 94
sleep 2
"$desk" windows | grep foon

front "$two"
sleep 1
"$desk" click 1520 260
sleep 1
osascript -e 'tell application "System Events" to keystroke "v" using command down'
sleep 1
"$desk" click 1767 260
sleep 6
"$desk" windows | grep foon
screencapture -x -D 2 "$out/x-caller.png"
shot 4-ringing-as-it-comes
place "$one" 280 150 720 508
away
shot 4-ringing 3
for name in one two; do cat "$out/$name.log"; done
kill "$one" "$two" "$screen"
