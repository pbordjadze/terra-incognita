#!/usr/bin/env python3
"""Dragon Boats' placeholder icon (toys/dragonboats/icon.png, 1024 px), cut from the toy's own render: the two
boats' bows on an upright phone, the drums and the dragons' heads. The name and the final icon are the owner's.

    cd toys && cargo run --release -p dragonboats --bin dragonboats-check -- play dragonboats/plans/start.json build/dragonboats/out
    python3 tools/toys/dragonboats/icon.py toys/build/dragonboats/out/004.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    # the bows sit in the right of an upright frame, the far boat just under the middle and the near below it
    side = int(w * 0.78)
    left = w - side - int(w * 0.02)
    top = int(h * 0.4)
    icon = shot.crop((left, top, left + side, top + side)).resize((1024, 1024), Image.Resampling.LANCZOS)
    icon.save(ROOT / 'toys' / 'dragonboats' / 'icon.png')


if __name__ == '__main__':
    main()
