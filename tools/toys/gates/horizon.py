#!/usr/bin/env python3
"""The eastern horizon seen from Lalibela, Ethiopia: the ridge line the sunrise walks along through the year.

    python3 tools/toys/gates/horizon.py [--cache <dir>] [--at lon,lat] [--look]

Reads the ground from the AWS Terrain Tiles (Terrarium encoding, zoom 12, about 37 m: SRTM and others, via
Mapzen's elevation tiles on the AWS Open Data registry), stands an eye 1.7 m above the ground at the viewpoint,
and for each azimuth from 40 to 140 degrees (east of north, a tenth of a degree apart) walks out 20 km (a ridge past it would have to stand kilometres higher to show over the near hills) and
keeps the highest apparent altitude (the Earth's curvature and the usual refraction, k = 0.13, taken off).

Tiles are kept in --cache (by default the system's temporary directory). Writes toys/gates/data/horizon.json: {"at": [lon, lat, eye metres], "az0": 40, "step": 0.1, "alt": [...degrees],
"dist": [...km to the ridge that makes it]}. Never hand-edit it; rebuild. With --look, prints the profile as
text and the sun's rising azimuth at each solstice and equinox on it, and writes nothing.
"""
import argparse
import io
import json
import math
import tempfile
import urllib.request
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / 'toys' / 'gates' / 'data' / 'horizon.json'
TILES = 'https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x}/{y}.png'
Z = 12
# The viewpoint: the terrace by Bete Giyorgis, on the rock west of the town, looking east over the churches.
AT = (39.0410, 12.0320)
EYE = 1.7
REACH_KM = 20.0
AZ0, AZ1, STEP = 40.0, 140.0, 0.1
R_EARTH = 6371000.0
K_REFRACT = 0.13


def fetch(url: str, cache: Path) -> bytes:
    name = cache / ''.join(c if c.isalnum() else '_' for c in url)[-180:]
    if name.exists():
        return name.read_bytes()
    req = urllib.request.Request(url, headers={'User-Agent': 'terra-incognita data build'})
    with urllib.request.urlopen(req, timeout=60) as r:
        data = r.read()
    name.write_bytes(data)
    return data


class Ground:
    """Heights by (lon, lat) from the Terrarium tiles, bilinear, tiles fetched as they are needed."""

    def __init__(self, cache: Path):
        self.cache = cache
        self.tiles: dict[tuple[int, int], np.ndarray] = {}

    def tile(self, x: int, y: int) -> np.ndarray:
        if (x, y) not in self.tiles:
            png = fetch(TILES.format(z=Z, x=x, y=y), self.cache)
            a = np.asarray(Image.open(io.BytesIO(png)).convert('RGB'), np.float64)
            self.tiles[(x, y)] = a[..., 0] * 256 + a[..., 1] + a[..., 2] / 256 - 32768
        return self.tiles[(x, y)]

    def px(self, lon: float, lat: float) -> tuple[float, float]:
        k = 2 ** Z * 256
        fx = (lon + 180) / 360 * k
        fy = (1 - math.log(math.tan(math.radians(lat)) + 1 / math.cos(math.radians(lat))) / math.pi) / 2 * k
        return fx - 0.5, fy - 0.5

    def at(self, lon: float, lat: float) -> float:
        fx, fy = self.px(lon, lat)
        x0, y0 = math.floor(fx), math.floor(fy)
        tx, ty = fx - x0, fy - y0

        def h(x: int, y: int) -> float:
            return float(self.tile(x // 256, y // 256)[y % 256, x % 256])

        top = h(x0, y0) * (1 - tx) + h(x0 + 1, y0) * tx
        bot = h(x0, y0 + 1) * (1 - tx) + h(x0 + 1, y0 + 1) * tx
        return top * (1 - ty) + bot * ty


def profile(g: Ground, at: tuple[float, float]) -> tuple[list[float], list[float], float]:
    lon0, lat0 = at
    h0 = g.at(lon0, lat0) + EYE
    alts, dists = [], []
    n = round((AZ1 - AZ0) / STEP) + 1
    for i in range(n):
        az = math.radians(AZ0 + i * STEP)
        best, best_d = -5.0, 0.0
        d = 60.0
        while d < REACH_KM * 1000:
            dn, de = d * math.cos(az), d * math.sin(az)
            lat = lat0 + math.degrees(dn / R_EARTH)
            lon = lon0 + math.degrees(de / (R_EARTH * math.cos(math.radians(lat0))))
            drop = d * d * (1 - K_REFRACT) / (2 * R_EARTH)
            alt = math.degrees(math.atan2(g.at(lon, lat) - drop - h0, d))
            if alt > best:
                best, best_d = alt, d
            d += 20.0 if d < 3000 else 40.0
        alts.append(round(best, 3))
        dists.append(round(best_d / 1000, 2))
    return alts, dists, h0


def rising(alts: list[float], dec: float, lat: float) -> float:
    """The azimuth where the sun's upper limb first clears the profile, for a declination (degrees)."""
    phi, d = math.radians(lat), math.radians(dec)
    best = None
    for h_ in np.arange(-1.5, 30, 0.01):
        h = math.radians(h_)
        cos_a = (math.sin(d) - math.sin(phi) * math.sin(h)) / (math.cos(phi) * math.cos(h))
        az = math.degrees(math.acos(max(-1, min(1, cos_a))))
        i = round((az - AZ0) / STEP)
        if 0 <= i < len(alts) and h_ + 0.27 > alts[i] + 0.0:
            best = az
            break
    return best if best is not None else float('nan')


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument('--cache', default=str(Path(tempfile.gettempdir()) / 'gates-tiles'))
    ap.add_argument('--at', default=None)
    ap.add_argument('--look', action='store_true')
    a = ap.parse_args()
    cache = Path(a.cache)
    cache.mkdir(parents=True, exist_ok=True)
    at = tuple(float(v) for v in a.at.split(',')) if a.at else AT
    g = Ground(cache)
    alts, dists, h0 = profile(g, (at[0], at[1]))
    if a.look:
        print(f'eye {h0:.0f} m')
        for i in range(0, len(alts), 20):
            print(f'{AZ0 + i * STEP:6.1f}  {alts[i]:6.2f}  {dists[i]:6.1f} km  ' + '#' * max(0, int((alts[i] + 1) * 6)))
        for name, dec in [('June solstice', 23.44), ('equinox', 0.0), ('December solstice', -23.44)]:
            print(f'{name}: rises at azimuth {rising(alts, dec, at[1]):.1f}')
        return
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps({'at': [at[0], at[1], round(h0, 1)], 'az0': AZ0, 'step': STEP,
                               'alt': alts, 'dist': dists}, separators=(',', ':')) + '\n')
    print(f'wrote {OUT} ({len(alts)} azimuths, eye {h0:.0f} m)')


if __name__ == '__main__':
    main()
