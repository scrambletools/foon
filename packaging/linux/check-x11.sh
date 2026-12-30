#!/usr/bin/env bash
# Checks, in a container with only foon's packages installed, that they brought what foon loads under X11, and that its window opens there.
set -euo pipefail

missing=
for library in libX11.so.6 libX11-xcb.so.1 libXcursor.so.1 libXi.so.6 libxkbcommon-x11.so.0; do
    ldconfig -p | grep -F "$library " >/dev/null || missing="$missing $library"
done
if [ -n "$missing" ]; then
    echo "check-x11.sh: foon's packages did not bring$missing" >&2
    exit 1
fi

if command -v apt-get >/dev/null; then
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -q
    apt-get install -y -q --no-install-recommends xvfb xdotool dbus-daemon procps
elif command -v dnf >/dev/null; then
    dnf install -y -q xorg-x11-server-Xvfb xdotool dbus-daemon procps-ng util-linux
else
    pacman -S --noconfirm --needed xorg-server-xvfb xdotool dbus vulkan-swrast
fi

home=$(mktemp -d)
chown nobody "$home"
log=$home/foon.log
Xvfb :99 -screen 0 1280x900x24 -ac >/dev/null 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true' EXIT
export DISPLAY=:99
for _ in $(seq 60); do
    xdotool getdisplaygeometry >/dev/null 2>&1 && break
    sleep 1
done

runuser -u nobody -- env -u WAYLAND_DISPLAY HOME="$home" XDG_RUNTIME_DIR="$home" \
    dbus-run-session -- foon >"$log" 2>&1 &
app=$!
window=
for _ in $(seq "${FOON_X11_WAIT:-60}"); do
    kill -0 "$app" 2>/dev/null || break
    window=$(xdotool search --onlyvisible --name foon 2>/dev/null | head -1) || true
    [ -z "$window" ] || break
    sleep 1
done
[ -z "$window" ] || sleep 10
if [ -z "$window" ] || ! kill -0 "$app" 2>/dev/null || ! xdotool getwindowname "$window"; then
    cat "$log" >&2
    echo "check-x11.sh: foon's window did not open and stay open under X11" >&2
    exit 1
fi
pkill -x foon || true
echo "foon's window opened under X11"
