app=$PWD/target/macos/foon-dev.app
mkdir -p shots
cat >/tmp/win.swift <<'S'
import AppKit
let pid = Int32(CommandLine.arguments[1])!
let a = NSRunningApplication(processIdentifier: pid)!
let w = (CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]).filter { ($0["kCGWindowOwnerPID"] as! Int32) == pid && ($0["kCGWindowLayer"] as! Int) == 0 }
print("policy", a.activationPolicy.rawValue, "active", a.isActive, "hidden", a.isHidden, "windows", w.count, "front", NSWorkspace.shared.frontmostApplication?.localizedName ?? "-")
S
swiftc -o /tmp/win /tmp/win.swift
pid() { pgrep -f foon-dev.app/Contents/MacOS/foon | head -1; }
n=0
state() { n=$((n+1)); echo "== $1: $(/tmp/win "$(pid)")"; screencapture -x "shots/$n.png"; }
se() { osascript -e "tell application \"System Events\" to tell (first process whose unix id is $(pid)) to $1"; }
open -a TextEdit; sleep 3
open "$app"; sleep 8; state "started (want 0, active, 1 window)"
se 'click button 1 of window 1'; sleep 3; state "closed (want 1, not active, 0)"
se 'click menu bar item 1 of menu bar 2' & sleep 4; state "menu open"
se 'click menu item 1 of menu 1 of menu bar item 1 of menu bar 2'; sleep 4; state "opened from menu bar (want 0, active, 1)"
se 'keystroke "w" using command down'; sleep 3; state "closed by command W"
open "$app"; sleep 4; state "opened from Finder (want 0, active, 1)"
se 'set value of attribute "AXMinimized" of window 1 to true'; sleep 3; state "minimized (want 0)"
kill "$(pid)"; sleep 3; pid && echo "still there"
open -a TextEdit; sleep 1
open "$app" --args --background
for i in 1 2 3 4 5 6 7 8 9 10 11 12; do sleep 0.25; p=$(pid); [ -n "$p" ] && /tmp/win "$p"; done
sleep 4; state "background (want 1, 0)"
open "$app"; sleep 4; state "opened after background (want 0, active, 1)"
