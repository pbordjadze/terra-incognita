#!/usr/bin/env python3
"""Gores' plate (toys/gores/data/plate.png and countries.png): the Earth's data the engraving reads, at 2048 x 1024 (equirectangular, longitude across from -180, latitude down from 90, as Globe/ is), small enough to
load in a few short slices on a phone. Built from the repository's Globe/ (tools/globe/build.py), never
hand-edited:

  R  signed distance to the coast, in texels of the 4096 sheet: 128 + 2 d, for |d| <= 63 (land positive);
     from geo.png's fine field near the coast and its coarse one beyond, halved in size
  G  signed distance to a border between countries, texels of the 4096 sheet: 128 + 8 d, for |d| < 15
  B  hillshade (terrain.png's R: 128 flat, lit from the north-west), averaged
  A  255 (an opaque picture: a bundler that premultiplies changes nothing)
countries.png, grey: the region under each texel (1 + the index of its country's UN subregion among
globe.json's, sorted; 0 none), by the top-left texel of each four: the colourist washes whole regions, as a
sixteenth-century one did, not today's countries.

    python3 tools/toys/gores/build.py
"""
import json
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main():
    geo = np.asarray(Image.open(ROOT / 'Globe/geo.png').convert('RGBA')).astype(np.float32)
    ter = np.asarray(Image.open(ROOT / 'Globe/terrain.png').convert('RGBA')).astype(np.float32)
    ids = np.asarray(Image.open(ROOT / 'Globe/ids.png'))
    fine = (geo[..., 0] - 128) / 8
    coarse = (geo[..., 1] - 128) * 2
    coast = np.where(np.abs(fine) < 15, fine, coarse)
    border = (geo[..., 2] - 128) / 16

    def half(a):
        return 0.25 * (a[0::2, 0::2] + a[1::2, 0::2] + a[0::2, 1::2] + a[1::2, 1::2])

    r = np.clip(128 + 2 * half(coast), 0, 255)
    g = np.clip(128 + 8 * half(border), 0, 255)
    b = half(ter[..., 0])
    a = np.full(r.shape, 255.0)
    out = np.stack([r, g, b, a], -1).round().astype(np.uint8)
    countries = json.loads((ROOT / 'Globe/globe.json').read_text())['countries']
    subs = sorted({c['sub'] for c in countries})
    lut = np.zeros(256, np.uint8)
    for i, c in enumerate(countries):
        # the far south left unwashed, as unknown to the colourist as it was to the engraver
        lut[i + 1] = 0 if c['sub'] == 'Antarctica' else 1 + subs.index(c['sub'])
    Image.fromarray(lut[ids[0::2, 0::2]], 'L').save(ROOT / 'toys/gores/data/countries.png', optimize=True)
    dest = ROOT / 'toys/gores/data/plate.png'
    dest.parent.mkdir(parents=True, exist_ok=True)
    Image.fromarray(out, 'RGBA').save(dest, optimize=True)
    print(f'{dest.relative_to(ROOT)}: {out.shape[1]} x {out.shape[0]}, {dest.stat().st_size / 1e6:.1f} MB')


if __name__ == '__main__':
    main()
