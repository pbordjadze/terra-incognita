#!/usr/bin/env python3
"""Saltstraumen's placeholder icon (1024 px, toys/maelstrom/icon.png), drawn from code in the toy's manner:
one whirlpool in thick oil strokes, foam wound round a dark eye on the race's jade water. The name and the
final icon are the owner's.

    python3 tools/toys/maelstrom/icon.py
"""
import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[3]
N = 1024
rng = random.Random(7)


def stroke(d, pts, width, col, alpha=230):
    """A loaded brush: bristles as thin lines that run dry toward the end."""
    n = max(6, int(width / 5))
    for b in range(n):
        off = (b / (n - 1) - 0.5) * width
        c = tuple(max(0, min(255, v + rng.randint(-14, 14))) for v in col)
        dry = rng.uniform(0.6, 1.0)
        for i in range(len(pts) - 1):
            u = i / (len(pts) - 1)
            if u > dry:
                break
            (x, y), (x2, y2) = pts[i], pts[i + 1]
            ln = math.hypot(x2 - x, y2 - y) or 1
            nx, ny = -(y2 - y) / ln, (x2 - x) / ln
            d.line([(x + nx * off, y + ny * off), (x2 + nx * off, y2 + ny * off)], fill=c + (int(alpha * (1 - 0.4 * u)),), width=max(2, int(width / n * 1.7)))


def main():
    img = Image.new('RGBA', (N, N), (22, 46, 52, 255))
    d = ImageDraw.Draw(img, 'RGBA')
    # the race: long jade strokes down the stream
    for _ in range(420):
        x, y = rng.uniform(-60, N), rng.uniform(-60, N)
        ln = rng.uniform(80, 220)
        col = rng.choice([(70, 118, 110), (120, 170, 156), (40, 80, 82), (150, 182, 166)])
        stroke(d, [(x, y), (x + ln * 0.35, y - ln * 0.5), (x + ln * 0.6, y - ln)], rng.uniform(20, 46), col)
    cx, cy, R = N * 0.5, N * 0.53, N * 0.42
    # the whirlpool: bands wound in toward the eye, foam round its rim
    for arm in range(5):
        a0 = arm * 2 * math.pi / 5
        pts = []
        for j in range(40):
            u = j / 39
            a = a0 + u * 2.2 * math.pi
            r = R * (1.0 - 0.85 * u ** 0.8)
            pts.append((cx + r * math.cos(a), cy + r * math.sin(a) * 0.8))
        col = (236, 234, 220) if arm % 2 == 0 else (30, 62, 64)
        stroke(d, pts, 70 if arm % 2 == 0 else 60, col)
    d.ellipse([cx - 95, cy - 70, cx + 95, cy + 70], fill=(6, 14, 16, 255))
    stroke(d, [(cx - 80, cy - 52), (cx, cy - 66), (cx + 80, cy - 52)], 26, (150, 160, 150))
    img = img.filter(ImageFilter.SMOOTH)
    out = ROOT / 'toys' / 'maelstrom' / 'icon.png'
    img.convert('RGB').save(out)
    print(out)


if __name__ == '__main__':
    main()
