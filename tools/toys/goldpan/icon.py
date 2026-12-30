#!/usr/bin/env python3
"""Gold Pan's placeholder icon (toys/goldpan/icon.png, 1024 px), cut from the toy's own render: the pan
washed down to its black sand, the gold glinting in it, as a Mutoscope card shows it. The name and the final
icon are the owner's.

    cd toys && cargo run --release -p goldpan --bin goldpan-check -- play goldpan/plans/start.json build/goldpan/out
    python3 tools/toys/goldpan/icon.py toys/build/goldpan/out/016.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    # the pan sits at 38% of the height, its radius 40% of the width (toys/goldpan/src/scene.rs, Place)
    cx, cy, r = w * 0.5, h * 0.38, w * 0.4 * 1.06
    box = (round(cx - r), round(cy - r), round(cx + r), round(cy + r))
    shot.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys' / 'goldpan' / 'icon.png')


if __name__ == '__main__':
    main()
