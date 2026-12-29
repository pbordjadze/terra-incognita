#!/usr/bin/env python3
"""The Floods' placeholder icon (toys/floods/icon.png, 1024 px) cut from the toy's own render: a storm on the
near bank, its red runoff running into the river, the pirogue and the frogs. The name and the final icon are the
owner's.

    cd toys && cargo run --release -p floods --bin floods-check -- play floods/plans/near.json build/floods/near
    python3 tools/toys/floods/icon.py toys/build/floods/near/002.50.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    src = Image.open(sys.argv[1]).convert('RGB')
    w, h = src.size
    # the near pirogue and the frogs sit about two thirds of the way down (scene.rs's layout)
    side = int(w * 0.92)
    cx, cy = w // 2, int(h * 0.64)
    box = (cx - side // 2, cy - side // 2, cx + side // 2, cy + side // 2)
    src.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys/floods/icon.png')


if __name__ == '__main__':
    main()
