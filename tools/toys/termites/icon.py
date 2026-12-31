#!/usr/bin/env python3
"""Termites' placeholder icon (toys/termites/icon.png, 1024 px) cut from a shot of the toy itself: the
mound above the ground on the vacuum fluorescent panel, cropped square and scaled. The name and the final icon
are the owner's.

    cd toys && cargo run --release -p termites --bin termites-check -- play termites/plans/start.json /tmp/t
    python3 tools/toys/termites/icon.py /tmp/t/006.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    # the mound's spire to the nest's floor, centred
    side = int(w * 0.92)
    top = int(h * 0.16)
    box = ((w - side) // 2, top, (w + side) // 2, top + side)
    icon = shot.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS)
    out = ROOT / 'toys' / 'termites' / 'icon.png'
    icon.save(out, optimize=True)
    print(out)


if __name__ == '__main__':
    main()
