#!/usr/bin/env python3
"""Steelpan's placeholder icon (toys/steelpan/icon.png, 1024 px) cut from a render of its own pitch plan: the
painted pan's face, square. The name and the final icon are the owner's.

    toys/target/release/steelpan-check play toys/steelpan/plans/pitch.json /tmp/pitch
    python3 tools/toys/steelpan/icon.py /tmp/pitch/pitch.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    im = Image.open(sys.argv[1]).convert('RGB')
    w, h = im.size
    # the pan sits at the middle across and 0.43 down an upright screen, its radius 0.465 of the width
    r = 0.49 * w
    cx, cy = 0.5 * w, 0.43 * h
    box = (int(cx - r), int(cy - r), int(cx + r), int(cy + r))
    im.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys' / 'steelpan' / 'icon.png')


if __name__ == '__main__':
    main()
