#!/usr/bin/env python3
"""Atacama's placeholder icon (toys/atacama/icon.png, 1024 px) cut from the toy's own render: the rain's
patch in bloom on the near plain, square round it. The name and the final icon are the owner's.

    cd toys && cargo run --release -p atacama --bin atacama-check -- play atacama/plans/rain.json build/atacama/rain
    python3 tools/toys/atacama/icon.py toys/build/atacama/rain/010.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    src = Image.open(sys.argv[1]).convert('RGB')
    w, h = src.size
    # the plan's rain falls at the "bare" anchor, three quarters across, a little below the middle
    side = int(w * 0.6)
    cx, cy = int(w * 0.7), int(h * 0.66)
    cx = min(max(cx, side // 2), w - side // 2)
    box = (cx - side // 2, cy - side // 2, cx + side // 2, cy + side // 2)
    src.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys/atacama/icon.png')


if __name__ == '__main__':
    main()
