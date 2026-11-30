#!/usr/bin/env python3
"""Draws Tisza Blooming's placeholder icon (1024 px, toys/mayflies/icon.png) as the toy draws: one pen's
white line on black, as Cohl's negative print shows it: a mayfly in flight, its sail of a wing up and its
long tails trailing, over a blossom of wings on the water. The name and the final icon are the owner's.

    python3 tools/toys/mayflies/icon.py
"""
import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[3]
N = 1024
S = 2  # drawn at twice the size and brought down, for a smooth line


def lum(p: float | tuple[int, ...]) -> float:
    """A pixel's value, whether the image gives a number or a tuple."""
    return float(p if isinstance(p, (int, float)) else p[0])


def main() -> None:
    rng = random.Random(1908)
    img = Image.new('L', (N * S, N * S), 0)
    d = ImageDraw.Draw(img)
    w = 13 * S

    def line(pts, close=False):
        p = [((x + rng.gauss(0, 2.5)) * S, (y + rng.gauss(0, 2.5)) * S) for x, y in pts]
        if close:
            p.append(p[0])
        d.line(p, fill=255, width=w, joint='curve')
        for q in (p[0], p[-1]):
            d.ellipse([q[0] - w / 2, q[1] - w / 2, q[0] + w / 2, q[1] + w / 2], fill=255)

    def fly(cx, cy, s):
        t = lambda x, y: (cx + x * s, cy - y * s)
        line([t(x, y * 1.8) for x, y in [(0.56, 0.03), (0.47, 0.09), (0.3, 0.1), (0.08, 0.08), (-0.2, 0.05), (-0.42, 0.02),
                                      (-0.56, 0.05), (-0.45, -0.04), (-0.2, -0.05), (0.1, -0.06), (0.33, -0.06), (0.5, -0.03)]], True)
        line([t(0.26, 0.09), t(0.16, 0.62), t(-0.05, 1.12), t(-0.3, 0.6), t(-0.08, 0.07)])
        line([t(-0.1, 0.06), t(-0.25, 0.32), t(-0.36, 0.38), t(-0.24, 0.04)])
        line([t(0.36, -0.05), t(0.56, -0.14), t(0.78, -0.12)])
        for spread in (0.25, 0.0):
            line([t(-0.56, 0.05), t(-1.0, -0.02 - spread * 0.5), t(-1.45, -0.14 - spread), t(-1.85, -0.32 - spread * 1.5)])

    fly(640, 440, 300)
    # the blossom on the water below
    cx, cy = 512, 860
    for k in range(6):
        a = k * math.pi / 3 + 0.4
        pts = []
        for u, o in [(0, 0), (0.45, 0.22), (0.8, 0), (0.45, -0.22), (0, 0)]:
            x = u * math.cos(a) - o * math.sin(a)
            y = u * math.sin(a) + o * math.cos(a)
            pts.append((cx + 150 * x, cy + 60 * y))
        line(pts)
    line([(60, 930), (330, 935), (700, 928), (964, 932)])
    img = img.resize((N, N), Image.Resampling.LANCZOS)
    glow = img.filter(ImageFilter.GaussianBlur(5))
    out = Image.new('RGB', (N, N))
    px = out.load()
    a, g = img.load(), glow.load()
    assert px is not None and a is not None and g is not None
    for y in range(N):
        for x in range(N):
            r = ((x - N / 2) ** 2 + (y - N / 2) ** 2) / (N * N / 2)
            v = min(255, lum(a[x, y]) * 0.92 + lum(g[x, y]) * 0.25 + 10) * (1 - 0.35 * r) + rng.gauss(0, 4)
            v = max(0, min(255, v))
            px[x, y] = (int(v), int(v * 0.985), int(v * 0.95))
    out.save(ROOT / 'toys' / 'mayflies' / 'icon.png')


if __name__ == '__main__':
    main()
