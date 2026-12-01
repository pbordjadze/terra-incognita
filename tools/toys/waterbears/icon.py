#!/usr/bin/env python3
"""Water Bears' icon (toys/waterbears/icon.png, 1024 px): cut from one of the toy's own drawings, so the
icon is the ink and the camera the toy draws with (a toy that draws its own icon writes it by its own tool:
tools/toys/icon.py's header). Play a plan with the check first, then crop a square round a point of a shot:

    cd toys && cargo run --release -p waterbears --bin waterbears-check -- play waterbears/plans/start.json build/wb/start
    python3 tools/toys/waterbears/icon.py toys/build/wb/start/003.00.png <x px> <y px> <side px>
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot, x, y, side = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
    im = Image.open(shot).convert('RGB')
    half = side // 2
    box = (max(0, x - half), max(0, y - half), min(im.width, x + half), min(im.height, y + half))
    out = ROOT / 'toys' / 'waterbears' / 'icon.png'
    im.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(out)
    print(out)


if __name__ == '__main__':
    main()
