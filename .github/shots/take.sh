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

look light
killall Dock
start one Studio
one=$started
sleep 12
"$desk" windows
shot 01-first
place "$one" 430 110 420 580
shot 02-home
at() { "$desk" "$1" $((430 + $2)) $((110 + $3)); }
at click 336 296
shot 03-link 5
at click 384 64
shot 04-settings
for x in 60 135 210 285 360; do
  at click $x 150
  shot "05-tab-$x"
done
look dark
shot 06-dark 4
"$desk" windows
cat "$out/one.log"
kill "$one" "$screen"
