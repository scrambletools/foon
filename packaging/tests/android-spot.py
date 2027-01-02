"""Prints the middle of the last thing on the screen that reads as one of foon's texts: android-spot.py FTL KEY < window.xml"""
import re
import sys
import xml.etree.ElementTree as ET

text = open(sys.argv[1], encoding="utf-8").read()
wanted = re.search(rf"^{re.escape(sys.argv[2])} = (.+)$", text, re.M).group(1).strip()
screen = sys.stdin.read()
start = screen.find("<?xml")
found = None
try:
    for node in ET.fromstring(screen[start:].replace("\r", "").strip().encode()).iter("node"):
        if wanted in (node.get("text"), node.get("content-desc")):
            left, top, right, bottom = map(int, re.findall(r"-?\d+", node.get("bounds")))
            if right > left and bottom > top:
                found = (left + right) // 2, (top + bottom) // 2
except ET.ParseError:
    pass
if found is None:
    sys.exit(1)
print(*found)
