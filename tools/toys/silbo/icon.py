#!/usr/bin/env python3
"""Draws Silbo's placeholder icon from code (1024 px, toys/silbo/icon.png): the far side of a barranco at
dusk, its terraces, and a whistled word's line in the sky, inked and painted as a cel (the name and the final
icon are the owner's).

    python3 tools/toys/silbo/icon.py
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]
N = 1024
INK = (44, 28, 23, 255)


def main() -> None:
    img = Image.new('RGBA', (N, N))
    d = ImageDraw.Draw(img)
    for y in range(N):
        k = y / N
        sky = (int(84 + 160 * k), int(132 + 90 * k), int(188 - 20 * k), 255)
        d.line([(0, y), (N, y)], fill=sky)
    d.ellipse([700, 420, 820, 540], fill=(252, 240, 214, 255))
    # the sea, then the far side's skyline and its terraces
    d.rectangle([0, 600, N, N], fill=(52, 92, 140, 255))

    def top(x: float) -> float:
        return 640 + 200 * max(0.0, (0.8 - x / N) / 0.8) ** 1.4

    poly = [(x, top(x)) for x in range(0, N + 1, 8)] + [(N, N), (0, N)]
    d.polygon(poly, fill=(150, 130, 80, 255))
    for k in range(1, 12):
        pts = [(x, top(x) + k * 34 * (1 + 0.3 * math.sin(x / 140 + k))) for x in range(0, N + 1, 8)]
        d.line(pts, fill=(100, 82, 60, 255), width=5)
        if k % 2:
            band = [(x, y + 3) for x, y in pts] + [(x, y + 28) for x, y in reversed(pts)]
            d.polygon(band, fill=(108, 132, 70, 255))
    # the whistled word: low, a dip, low, a bend up and a break, high
    line = [(140, 330), (230, 330), (270, 400), (310, 330), (400, 330), (440, 230)]
    second = [(520, 210), (560, 190), (690, 190)]
    for pts in (line, second):
        d.line(pts, fill=INK, width=44, joint='curve')
        for p in (pts[0], pts[-1]):
            d.ellipse([p[0] - 22, p[1] - 22, p[0] + 22, p[1] + 22], fill=INK)
        d.line(pts, fill=(252, 244, 222, 255), width=28, joint='curve')
        for p in (pts[0], pts[-1]):
            d.ellipse([p[0] - 14, p[1] - 14, p[0] + 14, p[1] + 14], fill=(252, 244, 222, 255))
    img.convert('RGB').save(ROOT / 'toys' / 'silbo' / 'icon.png')


if __name__ == '__main__':
    main()
