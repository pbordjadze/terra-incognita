#!/usr/bin/env python3
"""Ringing's placeholder icon (toys/ringing/icon.png, 1024 px), cut from the toy's own render: the ceiling's
rose with the ropes coming down round it, in watercolour on card. The name and the final icon are the owner's.

    cd toys && cargo run --release -p ringing --bin ringing-check -- play ringing/plans/start.json build/ringing/out
    python3 tools/toys/ringing/icon.py toys/build/ringing/out/008.00.png
"""

import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    # a square round the middle of a phone's frame: the rose, the ring of rope holes and the sallies near them
    side = int(w * 0.9)
    left = (w - side) // 2
    top = (h - side) // 2
    icon = shot.crop((left, top, left + side, top + side)).resize((1024, 1024), Image.Resampling.LANCZOS)
    icon.save(ROOT / 'toys' / 'ringing' / 'icon.png')


if __name__ == '__main__':
    main()
