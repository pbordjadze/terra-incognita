#!/usr/bin/env python3
"""The checkers toy's icon (toys/checkers/icon.png, 1024 px): the middle sixteen squares of a real print,
cropped from a frame of the toy's own render (the name and the final icon are
the owner's).

    cd toys && ../target/release/checkers-check play checkers/plans/start.json /tmp/ck   # or any shot
    python3 tools/toys/checkers/icon.py /tmp/ck/000.10.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    side = min(w, h * 0.6) * 0.94 / 8.0 * 2.0
    # the board's middle is the frame's; two squares each way from it
    cx, cy = w / 2, h / 2
    box = (int(cx - side), int(cy - side), int(cx + side), int(cy + side))
    shot.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys' / 'checkers' / 'icon.png')


if __name__ == '__main__':
    main()
