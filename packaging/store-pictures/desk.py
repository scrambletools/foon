#!/usr/bin/env python3
"""desk.py FOLDER light|dark OUT: puts FOLDER's pictures of foon's windows on a plain desk of 2880 x 1800, where and as large as they were on the screen."""
import sys

from PIL import Image, ImageDraw, ImageFilter

folder, look, out = sys.argv[1:]
top, bottom = ((236, 237, 239), (196, 199, 204)) if look == "light" else ((58, 60, 64), (24, 25, 28))
size = (2880, 1800)
desk = Image.new("RGB", size)
draw = ImageDraw.Draw(desk)
for y in range(size[1]):
    share = y / size[1]
    draw.line([(0, y), (size[0], y)], tuple(round(a + (b - a) * share) for a, b in zip(top, bottom)))
# The list has the front window first.
for line in reversed(open(f"{folder}/windows").read().splitlines()):
    _, window, _, x, y, width, _ = line.split()[:7]
    picture = Image.open(f"{folder}/window-{window}.png").convert("RGBA")
    assert picture.width == 2 * int(width), f"{picture.size} for {line}"
    at = (2 * int(x), 2 * int(y))
    shade = Image.new("L", size)
    shade.paste(picture.getchannel("A").point(lambda a: a * 2 // 5), (at[0], at[1] + 24))
    desk.paste((0, 0, 0), mask=shade.filter(ImageFilter.GaussianBlur(36)))
    desk.paste(picture, at, picture)
desk.save(out, optimize=True)
