#!/usr/bin/env python3
"""Draws Hail's placeholder icon (1024 px, toys/hail/icon.png): a hailstone cut open, its clear and white
rings on a madder card, on indigo batik. The name and the final icon are the owner's.

    python3 tools/toys/hail/icon.py
"""
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]
N = 1024
RINGS = [(0.10, 'w'), (0.17, 'c'), (0.22, 'w'), (0.27, 'c'), (0.31, 'w'), (0.36, 'c'), (0.40, 'w')]


def main() -> None:
    img = Image.new('RGB', (N, N), (36, 47, 80))
    d = ImageDraw.Draw(img)
    c = N / 2
    d.ellipse([c - 0.44 * N + 18, c - 0.44 * N + 26, c + 0.44 * N + 18, c + 0.44 * N + 26], fill=(18, 22, 40))
    d.ellipse([c - 0.44 * N, c - 0.44 * N, c + 0.44 * N, c + 0.44 * N], fill=(194, 51, 36))
    for r, kind in reversed(RINGS):
        col = (250, 247, 237) if kind == 'w' else (102, 133, 163)
        d.ellipse([c - r * N, c - r * N, c + r * N, c + r * N], fill=col, outline=(90, 102, 128), width=4)
    img.save(ROOT / 'toys' / 'hail' / 'icon.png')


if __name__ == '__main__':
    main()
