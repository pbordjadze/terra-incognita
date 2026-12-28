#!/usr/bin/env python3
"""Bark Spider's placeholder icon (toys/barkspider/icon.png, 1024 px), cut from the toy's own render: the new orb
web hung from its bridge over the reed, the spider at its hub and the first mayflies wrapped. The name and the
final icon are the owner's.

    cd toys && cargo run --release -p barkspider --bin barkspider-check -- play barkspider/plans/cast.json build/barkspider/cast
    python3 tools/toys/barkspider/icon.py toys/build/barkspider/cast/028.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    # at 28 s the camera has closed on the web, which hangs a little left of the middle, just under halfway down
    side = int(w * 0.8)
    left = int(w * 0.1)
    top = int(h * 0.32)
    icon = shot.crop((left, top, left + side, top + side)).resize((1024, 1024), Image.Resampling.LANCZOS)
    icon.save(ROOT / 'toys' / 'barkspider' / 'icon.png')


if __name__ == '__main__':
    main()
