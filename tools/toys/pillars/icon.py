#!/usr/bin/env python3
"""Light Pillars' icon (toys/pillars/icon.png, 1024 px), cut from the toy's own picture rather than drawn
apart from it: a square around the pillars and their reflections in a render of the opening plan.

    cd toys && cargo run --release -p pillars --bin pillars-check -- play pillars/plans/start.json build/pillars/start
    python3 tools/toys/pillars/icon.py toys/build/pillars/start/004.00.png

The square is centred on the horizon (80% down the screen, `optics.rs`) and 70% of the screen wide.
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    im = Image.open(sys.argv[1]).convert('RGB')
    w, h = im.size
    side = int(w * 0.7)
    cx, cy = w // 2, int(h * 0.80) - side // 5
    box = (cx - side // 2, cy - side // 2, cx + side // 2, cy + side // 2)
    im.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys' / 'pillars' / 'icon.png')


if __name__ == '__main__':
    main()
