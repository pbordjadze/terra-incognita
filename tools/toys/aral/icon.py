#!/usr/bin/env python3
"""The Aral Sea's placeholder icon (toys/aral/icon.png, 1024 px) cut from the toy's own render: the sea part-gone,
square round the Large Aral. The name and the final icon are the owner's.

    cd toys && cargo run --release -p aral --bin aral-check -- play aral/plans/start.json build/aral/start
    python3 tools/toys/aral/icon.py toys/build/aral/start/016.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    src = Image.open(sys.argv[1]).convert('RGB')
    w, h = src.size
    # the Large Aral sits a little left of the middle, about two fifths of the way down (map.rs's view)
    side = int(w * 0.8)
    cx, cy = int(w * 0.44), int(h * 0.44)
    box = (cx - side // 2, cy - side // 2, cx + side // 2, cy + side // 2)
    src.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys/aral/icon.png')


if __name__ == '__main__':
    main()
