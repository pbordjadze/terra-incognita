#!/usr/bin/env python3
"""Mint Tea's placeholder icon (toys/mintea/icon.png, 1024 px) cut from one of its own renders: a square
round the glass held up to the lamp when served (the name and the final icon are the owner's).

    cd toys && ../../wt-target-mintea/release/mintea-check play mintea/plans/tilt.json /tmp/mintea/tilt
    python3 tools/toys/mintea/icon.py /tmp/mintea/tilt/served.png      # writes toys/mintea/icon.png

The shot must be a served glass at the plan's half size (590 x 1278) or any size of that shape.
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main(shot: str) -> None:
    im = Image.open(shot).convert('RGB')
    w, h = im.size
    # the served glass is held up on the wall left of the arch, its mouth at (0.27 w, 0.13 h)
    side = int(w * 0.5)
    cx, cy = int(w * 0.27), int(h * 0.22)
    box = (cx - side // 2, cy - side // 2, cx + side // 2, cy + side // 2)
    im.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys' / 'mintea' / 'icon.png')


if __name__ == '__main__':
    main(sys.argv[1])
