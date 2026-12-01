#!/usr/bin/env python3
"""Singing Ice's placeholder icon (1024 px, toys/singingice/icon.png), drawn from code as Marey's plates were
made: white subjects on black, a skipping stone's successive images arching over the black ice, every fifth
the stronger, and a stack of frozen bubbles below. The name and the final icon are the owner's.

    python3 tools/toys/singingice/icon.py
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[3]
N = 1024


def main() -> None:
    img = Image.new('RGB', (N, N), (9, 7, 6))
    light = Image.new('L', (N, N), 0)
    d = ImageDraw.Draw(light)
    # the stone: three skips, smaller as it goes, its images closer together far off
    x, k = 120.0, 0
    for hop, (length, height) in enumerate([(380, 300), (250, 150), (170, 70)]):
        steps = 11 - 2 * hop
        for i in range(steps + 1):
            u = i / steps
            px = x + length * u
            py = 700 - height * 4 * u * (1 - u)
            r = 26 - 6 * hop
            v = 255 if k % 5 == 4 else 190
            d.ellipse([px - r, py - r, px + r, py + r], fill=v)
            k += 1
        x += length
    # a stack of bubbles in the ice under the first touch
    for j in range(6):
        cx, cy = 300 + 6 * j, 790 + 30 * j
        rx, ry = 70 - 7 * j, 16 - j
        d.ellipse([cx - rx, cy - ry, cx + rx, cy + ry], outline=120 - 12 * j, width=6)
    # the far shore
    pts = [(i * 32, 260 - 18 * math.sin(i * 0.9) - 10 * math.sin(i * 2.3)) for i in range(34)]
    d.line(pts, fill=90, width=5)
    glow = light.filter(ImageFilter.GaussianBlur(14))
    lum = Image.blend(light, glow, 0.35)
    paper = Image.new('RGB', (N, N), (237, 227, 204))
    img = Image.composite(paper, img, lum)
    img.save(ROOT / 'toys' / 'singingice' / 'icon.png')


if __name__ == '__main__':
    main()
