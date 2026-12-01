#!/usr/bin/env python3
"""The Shaking Minarets' placeholder icon (toys/minarets/icon.png, 1024 px), cut from the toy's own render: the
two minarets on the façade's top, in pencil on the projected paper. The name and the final icon are the owner's.

    cd toys && cargo run --release -p minarets --bin minarets-check -- play minarets/plans/start.json build/minarets/out
    python3 tools/toys/minarets/icon.py toys/build/minarets/out/006.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    # the towers fill the top half of a phone's frame, from their finials an eighth of the way down to the
    # roof at the middle
    side = int(w * 0.96)
    left = (w - side) // 2
    top = int(h * 0.11)
    icon = shot.crop((left, top, left + side, top + side)).resize((1024, 1024), Image.Resampling.LANCZOS)
    icon.save(ROOT / 'toys' / 'minarets' / 'icon.png')


if __name__ == '__main__':
    main()
