#!/usr/bin/env python3
"""Giraffes' placeholder icon (1024 px, toys/giraffes/icon.png): the middle of the board, where the two
heads meet over the sun, cropped square from one of the toy's own renders (the name and the final icon are
the owner's).

    cd toys && cargo run --release -p giraffes --bin giraffes-check -- play giraffes/plans/ipad.json /tmp/ipad
    python3 tools/toys/giraffes/icon.py /tmp/ipad/001.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    side = min(w, h) * 3 // 4
    x, y = (w - side) // 2, (h - side) // 2
    square = shot.crop((x, y, x + side, y + side))
    square.resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys' / 'giraffes' / 'icon.png')


if __name__ == '__main__':
    main()
