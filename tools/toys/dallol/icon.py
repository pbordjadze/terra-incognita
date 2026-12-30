#!/usr/bin/env python3
"""Dallol's icon (toys/dallol/icon.png, 1024 px) cut from the toy's own screen: a 96-pixel square of the
Spectrum's picture round the springs' green pools, each Spectrum pixel read at its middle and scaled up by whole pixels
(nearest), so the icon is the display file as the ULA shows it. The name and the final icon are the owner's.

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
    fit = min(w / 256 * 1.1, h / 512)
    scale = float(int(fit)) if fit >= 1 and int(fit) >= fit * 0.9 else fit
    ox, oy = round((w - 256 * scale) / 2), round((h - 512 * scale) / 2)
    # a square of the Spectrum's pixels: x 64..160, y 228..324 (the green pools by the springs, their rims)
    x0, y0, side = 64, 228, 96
    xs = [int(ox + (x0 + x + 0.5) * scale) for x in range(side)]
    ys = [int(oy + (y0 + y + 0.5) * scale) for y in range(side)]
    rows = [im.crop((0, gy, w, gy + 1)) for gy in ys]
    tile = Image.new('RGB', (side, side))
    for y, row in enumerate(rows):
        for x, gx in enumerate(xs):
            tile.paste(row.crop((gx, 0, gx + 1, 1)), (x, y))
    tile.resize((1024, 1024), Image.Resampling.NEAREST).save(ROOT / 'toys' / 'dallol' / 'icon.png')


if __name__ == '__main__':
    main(sys.argv[1])
