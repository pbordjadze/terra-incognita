#!/usr/bin/env python3
"""Castells' placeholder icon (toys/castells/icon.png, 1024 px): a square from the toy's own render, the top of
the tower with the enxaneta's hand raised (the aleta), so the icon is the film's own picture.

    cd toys && cargo run --release -p castells --bin castells-check -- play castells/plans/start.json <out>
    python3 tools/toys/castells/icon.py <out>/006.00.png toys/castells/icon.png

The shot at 6 s of `start.json` is the aleta at 1179x2556; the square is taken round the tower's upper half.
"""

import sys

from PIL import Image


def main() -> None:
    src, dst = sys.argv[1], sys.argv[2]
    im = Image.open(src).convert("RGB")
    w, h = im.size
    side = int(w * 0.86)
    left = (w - side) // 2
    top = int(h * 0.08)
    im.crop((left, top, left + side, top + side)).resize((1024, 1024), Image.Resampling.LANCZOS).save(dst)


if __name__ == "__main__":
    main()
