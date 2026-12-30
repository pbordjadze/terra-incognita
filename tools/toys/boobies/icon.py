#!/usr/bin/env python3
"""Boobies' icon from its own render (toys/boobies/icon.png, 1024 px): a square cut from a full-size shot of
the drum, centred on the pictures seen through the slits. The name and the final icon are the owner's.

    cd toys && cargo run --release -p boobies --bin boobies-check -- play boobies/plans/start.json /tmp/b
    python3 tools/toys/boobies/icon.py /tmp/b/002.00.png

The strip laid flat, to look at the drawings themselves: `BOOBIES_STRIP=1` before the check's `play`.
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    side = min(w, int(h * 0.42))
    cy = int(h * 0.44)
    x0 = (w - side) // 2
    square = shot.crop((x0, cy - side // 2, x0 + side, cy + side // 2))
    square.resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys' / 'boobies' / 'icon.png')


if __name__ == '__main__':
    main()
