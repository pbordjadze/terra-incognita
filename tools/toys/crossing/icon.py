#!/usr/bin/env python3
"""The Crossing's placeholder icon (1024 px, toys/crossing/icon.png): a square of the toy's own painted canvas, the
leap off the far bank into the river, cut from one of its check's shots (the name and the final icon are the
owner's). Run from the repository's root after playing a plan:

    python3 tools/toys/crossing/icon.py <shot.png> [left top size]   # e.g. build/crossing/out/start/012.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    left, top, size = (int(v) for v in sys.argv[2:5]) if len(sys.argv) >= 5 else (90, 760, 900)
    icon = shot.crop((left, top, left + size, top + size)).resize((1024, 1024), Image.Resampling.LANCZOS)
    icon.save(ROOT / 'toys' / 'crossing' / 'icon.png')


if __name__ == '__main__':
    main()
