#!/usr/bin/env python3
"""Taymyr's icon (toys/taymyr/icon.png, 1024 px): a square cut from a full-size render of the toy (a
1179x2556 still from `taymyr-check` running plans/start.json), around the file of swimming reindeer.

    python3 tools/toys/taymyr/icon.py <still.png> [left top side]
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    src = Image.open(sys.argv[1]).convert('RGB')
    left, top, side = (int(v) for v in sys.argv[2:5]) if len(sys.argv) >= 5 else (100, 900, 1000)
    icon = src.crop((left, top, left + side, top + side)).resize((1024, 1024), Image.Resampling.LANCZOS)
    icon.save(ROOT / 'toys' / 'taymyr' / 'icon.png')


if __name__ == '__main__':
    main()
