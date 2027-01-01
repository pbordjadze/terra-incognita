#!/usr/bin/env python3
"""Abu Simbel's placeholder icon (toys/abusimbel/icon.png, 1024 px): the lit gods cropped from a full-size
render of the toy itself (a shot of plans/start.json), so the icon is drawn by the same code as the toy.
The name and the final icon are the owner's.

    python3 tools/toys/abusimbel/icon.py <shot.png>      # e.g. a start.json shot at 4 s, 1179x2556
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    im = Image.open(sys.argv[1]).convert('RGB')
    w, h = im.size
    # the four gods sit about 40% down the screen, across its middle
    side = int(w * 0.86)
    cx, cy = w // 2, int(h * 0.36)
    box = (cx - side // 2, cy - side // 2, cx + side // 2, cy + side // 2)
    im.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys/abusimbel/icon.png')


if __name__ == '__main__':
    main()
