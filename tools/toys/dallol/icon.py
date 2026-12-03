#!/usr/bin/env python3
"""Dallol's icon (toys/dallol/icon.png, 1024 px) cut from the toy's own screen: a 96-pixel square of the
Spectrum's picture round the dome's top and the sun, scaled up by whole pixels (nearest), so the icon is the
display file as the ULA shows it. The name and the final icon are the owner's.

    cd toys && cargo run --release -p dallol --bin dallol-check -- play dallol/plans/start.json build/dallol/out
    python3 tools/toys/dallol/icon.py toys/build/dallol/out/006.00.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main(shot: str) -> None:
    im = Image.open(shot).convert('RGB')
    w, h = im.size
    # the picture's place on the glass, as ula.rs's Place::of lays it
    scale = max(1, int(min(w / 264, h / 200)))
    ox, oy = round((w - 256 * scale) / 2), round((h - 192 * scale) / 2)
    # a square of the Spectrum's pixels: x 112..208, y 40..136 (the chimneys, the horizon, the sun)
    x0, y0, side = 112, 40, 96
    box = (ox + x0 * scale, oy + y0 * scale, ox + (x0 + side) * scale, oy + (y0 + side) * scale)
    tile = im.crop(box).resize((side, side), Image.Resampling.NEAREST)
    tile.resize((1024, 1024), Image.Resampling.NEAREST).save(ROOT / 'toys' / 'dallol' / 'icon.png')


if __name__ == '__main__':
    main(sys.argv[1])
