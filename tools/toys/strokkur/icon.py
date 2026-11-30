#!/usr/bin/env python3
"""Strokkur's icon (toys/strokkur/icon.png, 1024 px), cut from the toy's own picture: a square of a full-size
phone frame of the fountain (the check's shot), the pool at its foot. Run from the repository's root:

    cd toys && cargo run --release -p strokkur --bin strokkur-check -- play strokkur/plans/start.json build/strokkur/out
    python3 tools/toys/strokkur/icon.py toys/build/strokkur/out/002.40.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    # the square whose foot is just under the pool (the pool's middle is 0.75 of the way down)
    side = w
    top = int(h * 0.772) - side
    icon = shot.crop((0, top, side, top + side)).resize((1024, 1024), Image.Resampling.LANCZOS)
    icon.save(ROOT / 'toys' / 'strokkur' / 'icon.png')


if __name__ == '__main__':
    main()
