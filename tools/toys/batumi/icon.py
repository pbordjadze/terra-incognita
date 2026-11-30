#!/usr/bin/env python3
"""Batumi's icon (toys/batumi/icon.png, 1024 px): a square cut from a full-size render of the toy's
opening (a 1179x2556 still from `batumi-check` running plans/start.json), around the kettle's lower turns over the sea and the plain.

    python3 tools/toys/batumi/icon.py <still.png> [left top side]
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    src = Image.open(sys.argv[1]).convert('RGB')
    left, top, side = (int(v) for v in sys.argv[2:5]) if len(sys.argv) >= 5 else (140, 1000, 950)
    icon = src.crop((left, top, left + side, top + side)).resize((1024, 1024), Image.Resampling.LANCZOS)
    icon.save(ROOT / 'toys' / 'batumi' / 'icon.png')


if __name__ == '__main__':
    main()
