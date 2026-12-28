#!/usr/bin/env python3
"""Draws Bowers' placeholder icon (1024 px, toys/bowers/icon.png) from code, in the toy's own manner: a
painted cel of a blue feather and a bottle top on a court of straw, over brown leaf litter. The name and
the final icon are the owner's.

    python3 tools/toys/bowers/icon.py
"""
import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[3]
N = 1024
INK = (18, 13, 18, 255)


def leaf(d: ImageDraw.ImageDraw, rnd: random.Random) -> None:
    cx, cy = rnd.uniform(-60, N + 60), rnd.uniform(-60, N + 60)
    a = rnd.uniform(0, math.tau)
    ln, wd = rnd.uniform(70, 150), rnd.uniform(18, 40)
    col = rnd.choice([(140, 98, 48), (118, 62, 30), (66, 43, 25), (128, 112, 86), (92, 95, 44), (168, 138, 94)])
    pts = []
    for k in range(24):
        t = -1 + 2 * k / 23
        pts.append((t * ln, wd * (1 - t * t)))
    for k in range(24):
        t = 1 - 2 * k / 23
        pts.append((t * ln, -wd * (1 - t * t)))
    c, s = math.cos(a), math.sin(a)
    d.polygon([(cx + c * x - s * y, cy + s * x + c * y) for x, y in pts], fill=col)
    d.line([(cx - c * ln, cy - s * ln), (cx + c * ln, cy + s * ln)], fill=tuple(int(v * 0.7) for v in col), width=3)


def main() -> None:
    rnd = random.Random(7)
    img = Image.new('RGBA', (N, N), (40, 28, 18, 255))
    d = ImageDraw.Draw(img)
    for _ in range(420):
        leaf(d, rnd)
    img = img.filter(ImageFilter.GaussianBlur(1.6))
    d = ImageDraw.Draw(img)
    # the court's straw
    for _ in range(500):
        x, y = rnd.gauss(N / 2, 230), rnd.gauss(N * 0.56, 120)
        a = rnd.uniform(-0.5, 0.5)
        ln = rnd.uniform(14, 34)
        d.line([(x - math.cos(a) * ln, y - math.sin(a) * ln), (x + math.cos(a) * ln, y + math.sin(a) * ln)],
               fill=rnd.choice([(219, 201, 128), (180, 153, 85), (236, 222, 158)]), width=5)
    # a rosella's blue tail feather, inked then painted
    for r_add, col in ((12, INK), (0, (43, 110, 224))):
        for x, r in ((-240, 34), (-110, 58), (20, 74), (150, 66)):
            cx, cy = N / 2 + x * 0.9, N * 0.44 - x * 0.45
            d.ellipse([cx - r - r_add, cy - r - r_add, cx + r + r_add, cy + r + r_add], fill=col)
    d.line([(N / 2 - 330, N * 0.44 + 150), (N / 2 + 170, N * 0.44 - 85)], fill=(20, 51, 132), width=10)
    # a blue bottle top
    cx, cy, r = N * 0.68, N * 0.70, 92
    d.ellipse([cx - r - 12, cy - r - 12, cx + r + 12, cy + r + 12], fill=INK)
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(31, 89, 216))
    d.ellipse([cx - r * 0.72, cy - r * 0.72, cx + r * 0.72, cy + r * 0.72], outline=(148, 191, 252), width=22)
    img.convert('RGB').save(ROOT / 'toys' / 'bowers' / 'icon.png')


if __name__ == '__main__':
    main()
