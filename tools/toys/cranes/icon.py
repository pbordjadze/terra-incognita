#!/usr/bin/env python3
"""Cranes' placeholder icon (toys/cranes/icon.png, 1024 px): a square from the toy's own picture, the
reader's crane standing in the moonlit channel, taken from the start plan's shot at 14 s. The name and
the final icon are the owner's.

    cd toys && cargo build --release -p cranes --bin cranes-check
    <target>/release/cranes-check play cranes/plans/start.json /tmp/cranes-start
    python3 tools/toys/cranes/icon.py /tmp/cranes-start/014.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main(shot: str) -> None:
    img = Image.open(shot).convert('RGB')
    w, h = img.size
    side = w
    top = int(h * 0.30)
    square = img.crop((0, top, side, top + side)).resize((1024, 1024), Image.Resampling.LANCZOS)
    square.save(ROOT / 'toys' / 'cranes' / 'icon.png')


if __name__ == '__main__':
    main(sys.argv[1])
