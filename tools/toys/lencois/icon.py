#!/usr/bin/env python3
"""Lençóis' placeholder icon (toys/lencois/icon.png, 1024 px), cut from one of the toy's own frames: the
lagoon in its hollow, as the film shows it. The name and the final icon are the owner's.

    cd toys && cargo run --release -p lencois --bin lencois-check -- play lencois/plans/start.json build/lencois/out
    python3 tools/toys/lencois/icon.py toys/build/lencois/out/<a shot>.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    # the hollow and its lagoon sit a little below the middle of a phone's frame
    side = int(w * 0.86)
    cx, cy = w // 2, int(h * 0.60)
    box = (cx - side // 2, cy - side // 2, cx + side // 2, cy + side // 2)
    shot.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys' / 'lencois' / 'icon.png')


if __name__ == '__main__':
    main()
