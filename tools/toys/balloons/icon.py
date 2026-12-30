#!/usr/bin/env python3
"""The Albuquerque Box's placeholder icon (toys/balloons/icon.png, 1024 px), cut from the toy's own render: the
nearest balloon in wax crayon and wash against the dawn over the Sandias. The name and the final icon are the
owner's.

    cd toys && cargo run --release -p balloons --bin balloons-check -- play balloons/plans/start.json build/balloons/out
    python3 tools/toys/balloons/icon.py toys/build/balloons/out/008.00.png 0.4 1.2 0.62

cx, cy (the square's centre) and side are shares of the shot's width; by default a square round the left
third, where the balloon flies early in the morning.
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    cx, cy, side = (float(a) for a in sys.argv[2:5]) if len(sys.argv) >= 5 else (0.35, 1.25, 0.7)
    s = int(w * side)
    left = int(w * cx - s / 2)
    top = int(w * cy - s / 2)
    left = max(0, min(w - s, left))
    top = max(0, min(h - s, top))
    icon = shot.crop((left, top, left + s, top + s)).resize((1024, 1024), Image.Resampling.LANCZOS)
    icon.save(ROOT / 'toys' / 'balloons' / 'icon.png')


if __name__ == '__main__':
    main()
