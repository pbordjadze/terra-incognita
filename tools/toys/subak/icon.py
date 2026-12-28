#!/usr/bin/env python3
"""Subak's placeholder icon (toys/subak/icon.png, 1024 px), cut from the toy's own render: the end of the first
subak's leaf, its shrine at the weir and its terraces, cut in the palm leaf. The name and the final icon are the
owner's.

    cd toys && cargo run --release -p subak --bin subak-check -- play subak/plans/start.json build/subak/out
    python3 tools/toys/subak/icon.py toys/build/subak/out/022.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    # the first subak's leaf lies about a fifth of the way down a phone's frame; its left end holds the shrine
    side = int(w * 0.42)
    x0 = int(w * 0.03)
    y0 = int(h * 0.245) - side // 2
    icon = shot.crop((x0, y0, x0 + side, y0 + side)).resize((1024, 1024), Image.Resampling.LANCZOS)
    icon.save(ROOT / 'toys' / 'subak' / 'icon.png')


if __name__ == '__main__':
    main()
