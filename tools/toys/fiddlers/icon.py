#!/usr/bin/env python3
"""Fiddlers' placeholder icon (toys/fiddlers/icon.png, 1024 px): a square cut from one of the toy's own shots,
a male with his claw going up and its flare, so the icon is the toy's own picture (the final icon is the owner's).

    cd toys && ../target/release/fiddlers-check play fiddlers/plans/start.json /tmp/fid-start   # any shot
    python3 tools/toys/fiddlers/icon.py <shot.png> <left> <top> <side>
"""

import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    shot, left, top, side = sys.argv[1], *(int(v) for v in sys.argv[2:])
    im = Image.open(shot).convert('RGB').crop((left, top, left + side, top + side))
    out = ROOT / 'toys/fiddlers/icon.png'
    im.resize((1024, 1024), Image.Resampling.LANCZOS).save(out, optimize=True)
    print(out)


if __name__ == '__main__':
    main()
