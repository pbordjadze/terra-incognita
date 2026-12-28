#!/usr/bin/env python3
"""Draws Homeward's placeholder icon from code (1024 px, toys/homeward/icon.png): the salt pan's painted
grid, the ant's looping way out in dots, its straight run home to the hole, and the ant. The name and the
final icon are the owner's.

    python3 tools/toys/homeward/icon.py
"""
import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[3]
N = 1024


def main() -> None:
    rnd = random.Random(1965)
    img = Image.new('RGB', (N, N), (226, 222, 212))
    d = ImageDraw.Draw(img)
    for i in range(0, N, 256):
        d.line([(i + 60, 0), (i + 60, N)], fill=(150, 147, 140), width=6)
        d.line([(0, i + 60), (N, i + 60)], fill=(150, 147, 140), width=6)
    nest = (300, 760)
    # the way out: a wandering line of dots with a loop in it
    x, y, a = nest[0], nest[1], -0.9
    pts = []
    for k in range(260):
        a += rnd.gauss(0, 0.12) + (0.09 if 120 < k < 175 else 0.0)
        x += 3.6 * math.cos(a)
        y += 3.6 * math.sin(a)
        pts.append((x, y))
    for px, py in pts[::9]:
        d.ellipse([px - 7, py - 7, px + 7, py + 7], fill=(60, 60, 62))
    end = pts[-1]
    d.line([end, nest], fill=(40, 40, 42), width=14)
    d.ellipse([nest[0] - 30, nest[1] - 30, nest[0] + 30, nest[1] + 30], fill=(18, 17, 16))
    # the ant at the far end, facing home
    ang = math.atan2(nest[1] - end[1], nest[0] - end[0])
    f = (math.cos(ang), math.sin(ang))

    def at(along: float, across: float) -> tuple[float, float]:
        return (end[0] + f[0] * along - f[1] * across, end[1] + f[1] * along + f[0] * across)

    ink = (16, 15, 14)
    for along, r in [(-60, 44), (-95, 38), (-20, 12), (60, 30)]:
        c = at(along, 0)
        d.ellipse([c[0] - r, c[1] - r, c[0] + r, c[1] + r], fill=ink)
    d.line([at(-8, 0), at(48, 0)], fill=ink, width=30)
    for root, sw in [(42, 0.8), (22, 0.0), (2, -0.8)]:
        for side in (-1, 1):
            knee = at(root + 60 * math.sin(sw), side * 60 * math.cos(sw))
            foot = at(root + 100 * math.sin(sw) + 10 * sw, side * 110 * math.cos(sw))
            d.line([at(root, 0), knee, foot], fill=ink, width=9)
    for side in (-1, 1):
        d.line([at(80, side * 10), at(120, side * 34), at(160, side * 70)], fill=ink, width=6)
    img = img.filter(ImageFilter.GaussianBlur(1.2))
    img.save(ROOT / 'toys' / 'homeward' / 'icon.png')


if __name__ == '__main__':
    main()
