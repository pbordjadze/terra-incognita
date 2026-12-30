#!/usr/bin/env python3
"""The sea round Bermuda for the sound-channel toy (toys/sofar/data/sea.bin), from the globe's own data.

    python3 tools/toys/sofar/sea.py [--preview <png>]

The chart is an azimuthal equidistant projection centred on Bermuda (32.3 N, 64.8 W): every distance from
the island is true, and near it every distance is nearly so, which is what a game of waits needs. It is
SIZE x SIZE cells, KM_CELL km each, x east and y north, row 0 the north edge. Each cell is two bytes:

  depth   the sea's depth, 0..255 for 0..DEPTH_MAX m (0 on land), from Globe/terrain.png's G
          (sea 127 - depth / 87 m), sampled bilinearly
  coast   the signed distance to the coast, 128 + 2 d for d in km (land positive), clamped to 0..255, from
          Globe/geo.png's fine (R, 128 + 8 px) and coarse (G, 128 + px / 2) fields, a pixel taken as
          9.77 km north-south and 9.77 cos(lat) east-west, averaged

Rebuild, never hand-edit. Needs numpy and Pillow.
"""
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / 'toys' / 'sofar' / 'data' / 'sea.bin'
LAT0, LON0 = 32.3, -64.8
SIZE = 640
KM_CELL = 7.5
DEPTH_MAX = 6500.0
R_EARTH = 6371.0


def lonlat(x: np.ndarray, y: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """The inverse azimuthal equidistant projection: km east and north of Bermuda to degrees."""
    p0, l0 = math.radians(LAT0), math.radians(LON0)
    rho = np.hypot(x, y)
    c = rho / R_EARTH
    with np.errstate(invalid='ignore', divide='ignore'):
        lat = np.arcsin(np.cos(c) * math.sin(p0) + np.where(rho > 0, y * np.sin(c) * math.cos(p0) / rho, 0.0))
        lon = l0 + np.arctan2(x * np.sin(c), rho * math.cos(p0) * np.cos(c) - y * math.sin(p0) * np.sin(c))
    return np.degrees(lon), np.degrees(lat)


def bilinear(img: np.ndarray, lon: np.ndarray, lat: np.ndarray) -> np.ndarray:
    h, w = img.shape
    fx = (lon + 180.0) / 360.0 * w - 0.5
    fy = (90.0 - lat) / 180.0 * h - 0.5
    x0 = np.floor(fx).astype(int)
    y0 = np.floor(fy).astype(int)
    ax, ay = fx - x0, fy - y0
    x0 %= w
    x1 = (x0 + 1) % w
    y0 = np.clip(y0, 0, h - 1)
    y1 = np.clip(y0 + 1, 0, h - 1)
    top = img[y0, x0] * (1 - ax) + img[y0, x1] * ax
    bot = img[y1, x0] * (1 - ax) + img[y1, x1] * ax
    return top * (1 - ay) + bot * ay


def build() -> np.ndarray:
    terrain = np.asarray(Image.open(ROOT / 'Globe' / 'terrain.png').convert('RGBA'), dtype=np.float64)
    geo = np.asarray(Image.open(ROOT / 'Globe' / 'geo.png').convert('RGBA'), dtype=np.float64)
    half = SIZE * KM_CELL / 2
    c = (np.arange(SIZE) + 0.5) * KM_CELL - half
    x, y = np.meshgrid(c, -c)
    lon, lat = lonlat(x, y)
    g = bilinear(terrain[:, :, 1], lon, lat)
    depth = np.clip((127.0 - g) * 87.0, 0.0, DEPTH_MAX)
    fine = (bilinear(geo[:, :, 0], lon, lat) - 128.0) / 8.0
    coarse = (bilinear(geo[:, :, 1], lon, lat) - 128.0) * 2.0
    px = np.where(np.abs(fine) < 15.5, fine, coarse)
    km = px * 9.77 * (0.5 + 0.5 * np.cos(np.radians(lat)))
    land = km > 0
    depth = np.where(land, 0.0, np.maximum(depth, 20.0))
    out = np.zeros((SIZE, SIZE, 2), dtype=np.uint8)
    out[:, :, 0] = np.clip(np.round(depth / DEPTH_MAX * 255.0), 0, 255)
    out[:, :, 1] = np.clip(np.round(128.0 + 2.0 * km), 0, 255)
    return out


def main() -> None:
    out = build()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_bytes(out.tobytes())
    print(f'wrote {OUT} ({OUT.stat().st_size} bytes)')
    if '--preview' in sys.argv:
        path = sys.argv[sys.argv.index('--preview') + 1]
        d = out[:, :, 0].astype(np.float64)
        shade = np.where(out[:, :, 1] > 128, 0, 60 + d * 0.7).astype(np.uint8)
        Image.fromarray(shade).save(path)
        print('preview', path)


if __name__ == '__main__':
    main()
