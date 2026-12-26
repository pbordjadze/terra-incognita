#!/usr/bin/env python3
"""The Wobbly Bridge's placeholder icon (toys/bridge/icon.png, 1024 px), cut from the toy's own render: the
harmonograph's card on its brass table with the figure the bridge and its crowd have drawn in ink. The name and the
final icon are the owner's.

    cd toys && cargo run --release -p bridge --bin bridge-check -- play bridge/plans/start.json build/bridge/out
    python3 tools/toys/bridge/icon.py toys/build/bridge/out/020.00.png
"""

import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert("RGB")
    w, h = shot.size
    # the card's middle, as table.rs lays it out: the sheet's foot (its top, plus the lesser of 0.4 h and 1.02 w),
    # then halfway down what is left
    top = max(h * 0.065, 120)
    foot = top + min(h * 0.4, w * 1.02)
    cy = foot + (h - foot) * 0.5
    side = int(w * 0.8)
    left = (w - side) // 2
    y0 = int(cy - side / 2)
    icon = shot.crop((left, y0, left + side, y0 + side)).resize(
        (1024, 1024), Image.Resampling.LANCZOS
    )
    icon.save(ROOT / "toys" / "bridge" / "icon.png")


if __name__ == "__main__":
    main()
