#!/usr/bin/env python3
"""Otters' placeholder icon (toys/otters/icon.png, 1024 px) cut from one of the toy's own frames: the near
otter's head and paws, as the check drew them (the name and the final icon are the owner's).

    cd toys && cargo run --release -p otters --bin otters-check -- play otters/plans/start.json /tmp/otters-start
    python3 tools/toys/otters/icon.py /tmp/otters-start/001.50.png    # a full-size (1179x2556) frame
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    frame = Image.open(sys.argv[1]).convert('RGB')
    w, h = frame.size
    # the near otter's head sits just below the middle; a square from the middle down takes it and its paws
    side = int(w * 0.62)
    cx, top = w // 2, int(h * 0.5) - int(side * 0.02)
    box = (cx - side // 2, top, cx + side // 2, top + side)
    frame.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys' / 'otters' / 'icon.png')


if __name__ == '__main__':
    main()
