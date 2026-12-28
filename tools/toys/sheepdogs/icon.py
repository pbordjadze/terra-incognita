#!/usr/bin/env python3
"""Sheepdogs' placeholder icon (toys/sheepdogs/icon.png, 1024 px), cut from the toy's own drawing: the count-in
shot of plans/duel.json (the flock gathered in the middle of the field, the rings drawn round it), its middle
square. The name and the final icon are the owner's.

    cd toys && cargo run --release -p sheepdogs --bin sheepdogs-check -- play sheepdogs/plans/duel.json build/sheepdogs/duel
    python3 tools/toys/sheepdogs/icon.py toys/build/sheepdogs/duel/count.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    side = min(w, h, 1024)
    x, y = (w - side) // 2, (h - side) // 2
    icon = shot.crop((x, y, x + side, y + side)).resize((1024, 1024), Image.Resampling.LANCZOS)
    icon.save(ROOT / 'toys' / 'sheepdogs' / 'icon.png')


if __name__ == '__main__':
    main()
