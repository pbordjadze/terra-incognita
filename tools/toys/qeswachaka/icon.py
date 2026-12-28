#!/usr/bin/env python3
"""Q'eswachaka's placeholder icon (toys/qeswachaka/icon.png, 1024 px), cut from the toy's own render: the grass
bridge running away over the gorge, the carrier on it. The name and the final icon are the owner's.

    cd toys && cargo run --release -p qeswachaka --bin qeswachaka-check -- play qeswachaka/plans/start.json build/qeswachaka/out
    python3 tools/toys/qeswachaka/icon.py toys/build/qeswachaka/out/008.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    # the span from the far bank, a quarter of the way down a phone's frame, to the near ropes below the middle
    side = int(w * 0.8)
    left = (w - side) // 2
    top = int(h * 0.24)
    icon = shot.crop((left, top, left + side, top + side)).resize((1024, 1024), Image.Resampling.LANCZOS)
    icon.save(ROOT / 'toys' / 'qeswachaka' / 'icon.png')


if __name__ == '__main__':
    main()
