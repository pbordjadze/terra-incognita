#!/usr/bin/env python3
"""Floatees' own data: the sea's floor and coast for the planet it draws and for where a toy runs ashore, and
the month's winds that push a floating toy faster than the water under it.

    python3 tools/toys/floatees/build.py [--cache <dir>]

Needs numpy, Pillow and h5py (the winds come as netCDF-4). Writes toys/floatees/data/sea.png and
toys/floatees/data/wind.bin. Never hand-edit them; rebuild. The month's currents are not here: the toy reads
Globe/ocean/OceanCurrents.png itself (its manifest names it; tools/ocean/build.py is its layout).

sea.png, RGBA8, 2048 x 1024, equirectangular (west edge 180 W, north at the top), from the globe's own
Globe/geo.png and Globe/terrain.png (tools/globe/build.py: Natural Earth's coast, GEBCO's heights):
  R  signed distance to the coast, land positive: 128 + 4 d, d in texels of this sheet (about 19.5 km
     each at the equator), clamped to +-31 texels
  G  the height: terrain.png's G (land 128 + metres / 50, sea 127 - metres / 87)
  B  terrain.png's hillshade (128 flat, lit from the north-west)
  A  255

wind.bin, the month's mean wind 10 m over the sea, little-endian, no header: 12 months (January first) of
90 rows (north first, cell centres 89 N to 89 S, two degrees each) of 180 columns (cell centres 179 W eastward,
two degrees each) of two i8, the eastward and northward wind in tenths of a metre a second (clamped to
+-12.7 m/s; the monthly means reach about 11). From the NCEP/NCAR Reanalysis 1's long-term monthly means of
the 10 m wind, 1991-2020 (NOAA PSL: uwnd.10m.mon.ltm.1991-2020.nc, vwnd...; Kalnay et al. 1996, BAMS 77,
437-471; public domain), interpolated bilinearly from its T62 Gaussian grid (1.875 degrees).
"""
import argparse
import urllib.request
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / 'toys' / 'floatees' / 'data'
PSL = 'https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/surface_gauss/'
W, H = 2048, 1024


def fetch(cache: Path, name: str) -> Path:
    path = cache / name
    if not path.exists():
        print('downloading', name, flush=True)
        with urllib.request.urlopen(PSL + name, timeout=300) as r:
            path.write_bytes(r.read())
    return path


def coast() -> np.ndarray:
    """geo.png's signed distance (its fine R near the coast, its coarse G beyond), halved to this sheet."""
    geo = np.asarray(Image.open(ROOT / 'Globe' / 'geo.png'), dtype=np.float32)
    fine, coarse = (geo[..., 0] - 128) / 8, (geo[..., 1] - 128) * 2
    d = np.where(np.abs(geo[..., 0] - 128) < 126, fine, coarse)        # in geo.png's texels (4096 wide)
    d = d.reshape(H, 2, W, 2).mean(axis=(1, 3)) / 2                       # this sheet's texels
    return np.clip(np.round(128 + 4 * d), 4, 252).astype(np.uint8)


def sea_sheet() -> None:
    terrain = np.asarray(Image.open(ROOT / 'Globe' / 'terrain.png'), dtype=np.float32)
    half = terrain.reshape(H, 2, W, 2, 4).mean(axis=(1, 3))
    rgba = np.stack([coast(), np.round(half[..., 1]).astype(np.uint8), np.round(half[..., 0]).astype(np.uint8),
                     np.full((H, W), 255, np.uint8)], -1)
    Image.fromarray(rgba, 'RGBA').save(OUT / 'sea.png', optimize=True)


def regrid(a: np.ndarray, lat: np.ndarray, lon: np.ndarray) -> np.ndarray:
    """(12, nlat, nlon) on the Gaussian grid (lat descending, lon from 0 east) to (12, 90, 180) at 2 degrees."""
    tlat = 89.0 - 2.0 * np.arange(90)
    tlon = -179.0 + 2.0 * np.arange(180)
    yi = np.interp(-tlat, -lat, np.arange(len(lat)))
    xi = (tlon % 360) / (lon[1] - lon[0])
    y0 = np.clip(np.floor(yi).astype(int), 0, len(lat) - 2)
    fy = (yi - y0)[:, None]
    x0 = np.floor(xi).astype(int)
    fx = (xi - x0)[None, :]
    x0, x1 = x0 % len(lon), (x0 + 1) % len(lon)
    out = np.empty((12, 90, 180), np.float32)
    for m in range(12):
        g = a[m]
        top = g[y0][:, x0] * (1 - fx) + g[y0][:, x1] * fx
        bot = g[y0 + 1][:, x0] * (1 - fx) + g[y0 + 1][:, x1] * fx
        out[m] = top * (1 - fy) + bot * fy
    return out


def winds(cache: Path) -> None:
    import h5py
    comps = []
    for v in ('uwnd', 'vwnd'):
        with h5py.File(fetch(cache, f'{v}.10m.mon.ltm.1991-2020.nc'), 'r') as f:
            comps.append(regrid(f[v][:].astype(np.float32), f['lat'][:], f['lon'][:]))
    both = np.stack(comps, -1)                                              # (12, 90, 180, 2)
    q = np.clip(np.round(both * 10), -127, 127).astype(np.int8)
    (OUT / 'wind.bin').write_bytes(q.tobytes())


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument('--cache', type=Path, default=Path('/tmp/floatees-cache'))
    args = ap.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    OUT.mkdir(parents=True, exist_ok=True)
    sea_sheet()
    winds(args.cache)
    for p in sorted(OUT.iterdir()):
        print(p.relative_to(ROOT), p.stat().st_size)


if __name__ == '__main__':
    main()
