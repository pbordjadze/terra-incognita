#!/usr/bin/env python3
"""Draws Sunstone's placeholder icon (1024 px, toys/sunstone/icon.png): the rhomb of Iceland spar on black
card, white paper and a foil edge, its two images of one dot, one darker than the other, and the horizon
behind. The name and the final icon are the owner's.

    python3 tools/toys/sunstone/icon.py
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]
N = 1024


def main() -> None:
    img = Image.new("RGB", (N, N), (6, 6, 6))
    d = ImageDraw.Draw(img)
    # the horizon and a comb of swell running to it
    hy = int(N * 0.36)
    d.rectangle([0, hy - 3, N, hy + 3], fill=(236, 234, 226))
    for k in range(-9, 10):
        x = N / 2 + k * 150
        d.line([(N / 2 + k * 8, hy + 6), (x, N)], fill=(120, 119, 115), width=4)
    # the rhomb, turned on the diagonal
    c = (N / 2, N * 0.62)
    side = N * 0.52
    a = (math.cos(-0.3) * side, math.sin(-0.3) * side)
    ang = -0.3 + math.radians(78)
    b = (math.cos(ang) * side * 0.8, math.sin(ang) * side * 0.8)

    def corner(u: float, k: float, grow: float = 1.0) -> tuple[float, float]:
        return (c[0] + (a[0] * u + b[0] * k) * grow, c[1] + (a[1] * u + b[1] * k) * grow)

    quad = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
    d.polygon([corner(u, k, 1.24) for u, k in quad], fill=(238, 236, 228))
    d.polygon([corner(u, k) for u, k in quad], fill=(196, 195, 190))
    pts = [corner(u, k) for u, k in quad]
    for i in range(4):
        d.line([pts[i], pts[(i + 1) % 4]], fill=(255, 255, 255), width=10)
    off = ((a[0] + b[0]) * 0.17, (a[1] + b[1]) * 0.17)
    r = N * 0.1
    for s, tone in ((-1, 40), (1, 150)):
        p = (c[0] + off[0] * s, c[1] + off[1] * s)
        d.ellipse([p[0] - r, p[1] - r, p[0] + r, p[1] + r], fill=(tone, tone, tone))
    img.save(ROOT / "toys" / "sunstone" / "icon.png")


if __name__ == "__main__":
    main()
