#!/usr/bin/env python3
"""Pisa's placeholder icon (toys/pisa/icon.png, 1024 px) cut from the toy's own render: the leaning tower
and the storey coming down onto it, square round the tower. The name and the final icon are the owner's.

    cd toys && cargo run --release -p pisa --bin pisa-check -- play pisa/plans/start.json build/pisa/start
    python3 tools/toys/pisa/icon.py toys/build/pisa/start/010.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    src = Image.open(sys.argv[1]).convert('RGB')
    w, h = src.size
    # the tower's foot is 0.42 of the way across and the lawn at 0.64 down (stage.rs's Layout)
    side = int(w * 0.78)
    cx, cy = int(w * 0.46), int(h * 0.42)
    box = (cx - side // 2, cy - side // 2, cx + side // 2, cy + side // 2)
    src.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys/pisa/icon.png')


if __name__ == '__main__':
    main()
