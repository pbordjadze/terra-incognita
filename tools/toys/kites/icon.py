#!/usr/bin/env python3
"""The kites toy's placeholder icon (toys/kites/icon.png, 1024 px): a square cut from one of its own shots,
round the two kites, so the icon is the toy's own cel and paint (the name and the final icon are the owner's).

    cd toys && ../target/release/kites-check play kites/plans/start.json /tmp/kites-start
    python3 tools/toys/kites/icon.py /tmp/kites-start/000.10.png [centre-x centre-y]
"""
import sys
from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[3] / 'toys' / 'kites' / 'icon.png'


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    cx = int(sys.argv[2]) if len(sys.argv) > 2 else w // 2
    cy = int(sys.argv[3]) if len(sys.argv) > 3 else h // 2
    side = min(w, h, 1024)
    x0 = max(0, min(w - side, cx - side // 2))
    y0 = max(0, min(h - side, cy - side // 2))
    shot.crop((x0, y0, x0 + side, y0 + side)).resize((1024, 1024), Image.Resampling.LANCZOS).save(OUT)
    print(f'icon: {OUT} from {sys.argv[1]} at {x0},{y0} ({side} px)')


if __name__ == '__main__':
    main()
