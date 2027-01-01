#!/usr/bin/env python3
"""A contact sheet of a plan's shots at half size, side by side, for looking at Basilisk's renders.

    python3 tools/toys/basilisk/sheet.py <out-dir> <sheet.png> [scale]
"""

import sys
from pathlib import Path

from PIL import Image


def main() -> None:
    out, dest = Path(sys.argv[1]), sys.argv[2]
    scale = float(sys.argv[3]) if len(sys.argv) > 3 else 0.5
    shots = sorted(p for p in out.glob('*.png') if not p.name.endswith('.stretch.png'))
    ims = [Image.open(p) for p in shots]
    w, h = int(ims[0].width * scale), int(ims[0].height * scale)
    sheet = Image.new('RGB', (w * len(ims), h), 'white')
    for i, im in enumerate(ims):
        sheet.paste(im.convert('RGB').resize((w, h)), (i * w, 0))
    sheet.save(dest)


if __name__ == '__main__':
    main()
