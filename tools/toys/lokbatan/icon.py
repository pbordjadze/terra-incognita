#!/usr/bin/env python3
"""Lökbatan's placeholder icon (toys/lokbatan/icon.png, 1024 px) cut from the toy's own render: the cone
held, its dome swelling, square round the crater. The name and the final icon are the owner's.

    cd toys && cargo run --release -p lokbatan --bin lokbatan-check -- play lokbatan/plans/burp.json build/lokbatan/burp
    python3 tools/toys/lokbatan/icon.py toys/build/lokbatan/burp/002.90.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    src = Image.open(sys.argv[1]).convert('RGB')
    w, h = src.size
    # the crater sits at the middle across, about a quarter of the way down (scene.rs's layout)
    side = int(w * 0.86)
    cx, cy = w // 2, int(h * 0.26)
    box = (cx - side // 2, cy - side // 2, cx + side // 2, cy + side // 2)
    src.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys/lokbatan/icon.png')


if __name__ == '__main__':
    main()
