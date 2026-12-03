#!/usr/bin/env python3
"""Builds the Kerguelen toy's sea (toys/kerguelen/data/sea.bin) from public sources.

    python3 tools/toys/kerguelen/build.py <cache-dir>

The grid is the toy's own: 4 km cells on a local flat map of the sea round the Kerguelen Islands, turned so
that the current runs down the phone (east is down, north to the right). Column i runs from 55 S (left) to
45 S (right), row j from 65 E (top) to 93 E (bottom); a degree of longitude is taken at 50 S.

  sea.bin     NX * NY bytes of depth (the sea floor's, 20 m a step, 0 on land, 255 at 5100 m or deeper),
            then NX * NY bytes of the signed distance to the coast (128 + 4 per km, land positive,
            clipped to +-31 km), both row by row from the top.
  island.bin  the main island drawn finer, for the coast's ink: IX * IY bytes of how much of each 0.5 km cell
              is land (0..255), softened over a cell or so, row by row from the top, over the box
              ISLAND (km on the toy's map: x0, y0, x1, y1). From the Terrarium tiles at zoom 9 (about 0.2 km a
              pixel here; SRTM on land), so the fjords and the Golfe du Morbihan are there.

Sources (fetched into the cache if missing): the coast from Natural Earth's 1:10m land (public domain);
the depths from Mapzen's Terrarium elevation tiles on AWS's open data registry (zoom 6, about 1.5 km a
pixel here; over the sea they are SRTM15+ / GEBCO), credited in toys/kerguelen/SOURCES.md.
"""

import io
import itertools
import json
import math
import sys
import urllib.request
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / "toys" / "kerguelen" / "data" / "sea.bin"
ISLAND_OUT = OUT.parent / "island.bin"
# keep in step with toys/kerguelen/src/drawing.rs (ISLAND, ISLAND_CELL)
ISLAND = (536.0, 232.0, 744.0, 420.0)
ISLAND_CELL = 0.5
IZ = 9
LAT0, LAT1 = -55.0, -45.0
LON0, LON1 = 65.0, 93.0
KM_LAT = 111.2
KM_LON = 111.32 * math.cos(math.radians(50.0))
CELL = 4.0
NX = round((LAT1 - LAT0) * KM_LAT / CELL)
NY = round((LON1 - LON0) * KM_LON / CELL)
LAND = "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_10m_land.geojson"
TILES = "https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x}/{y}.png"
Z = 6
SUPER = 4


def fetch(url: str, cache: Path) -> bytes:
    name = cache / "".join(c if c.isalnum() else "_" for c in url)[-180:]
    if name.exists():
        return name.read_bytes()
    req = urllib.request.Request(
        url, headers={"User-Agent": "terra-incognita data build"}
    )
    with urllib.request.urlopen(req, timeout=120) as r:
        data = r.read()
    name.write_bytes(data)
    return data


def cells(n: int = 1) -> tuple[np.ndarray, np.ndarray]:
    """Each (sub)cell's centre (lon, lat), rows down the screen (east), columns across (north)."""
    lat = LAT0 + (np.arange(NX * n) + 0.5) / (NX * n) * (LAT1 - LAT0)
    lon = LON0 + (np.arange(NY * n) + 0.5) / (NY * n) * (LON1 - LON0)
    la, lo = np.meshgrid(lat, lon)
    return lo, la


def rings(cache: Path) -> list[list[tuple[float, float]]]:
    """The land's outer rings that touch the box, as (lon, lat)."""
    land = json.loads(fetch(LAND, cache))
    out = []
    for f in land["features"]:
        g = f["geometry"]
        polys = g["coordinates"] if g["type"] == "MultiPolygon" else [g["coordinates"]]
        for p in polys:
            r = p[0]
            xs = [c[0] for c in r]
            ys = [c[1] for c in r]
            if max(xs) > LON0 and min(xs) < LON1 and max(ys) > LAT0 and min(ys) < LAT1:
                out.append([(c[0], c[1]) for c in r])
    return out


def to_px(lon: float, lat: float, n: int) -> tuple[float, float]:
    return (
        (lat - LAT0) / (LAT1 - LAT0) * NX * n,
        (lon - LON0) / (LON1 - LON0) * NY * n,
    )


def coast_distance(rs: list[list[tuple[float, float]]]) -> np.ndarray:
    """Signed km to the nearest coast segment, land positive."""
    img = Image.new("L", (NX * SUPER, NY * SUPER), 0)
    d = ImageDraw.Draw(img)
    segs = []
    for r in rs:
        d.polygon([to_px(lo, la, SUPER) for lo, la in r], fill=255)
        for a, b in itertools.pairwise(r):
            segs.append(
                (
                    (a[1] - LAT0) * KM_LAT,
                    (a[0] - LON0) * KM_LON,
                    (b[1] - LAT0) * KM_LAT,
                    (b[0] - LON0) * KM_LON,
                )
            )
    inside = (
        np.asarray(img, np.float32).reshape(NY, SUPER, NX, SUPER).mean(axis=(1, 3))
        > 127
    )
    s = np.array(segs, np.float64)
    ax, ay, bx, by = s[:, 0], s[:, 1], s[:, 2], s[:, 3]
    ex, ey = bx - ax, by - ay
    ll = np.maximum(ex * ex + ey * ey, 1e-9)
    dist = np.full((NY, NX), 1e9)
    cx = (np.arange(NX) + 0.5) * CELL
    for j in range(NY):
        cy = (j + 0.5) * CELL
        px = cx[:, None]
        t = np.clip(((px - ax) * ex + (cy - ay) * ey) / ll, 0, 1)
        dx = px - (ax + t * ex)
        dy = cy - (ay + t * ey)
        dist[j] = np.sqrt((dx * dx + dy * dy).min(axis=1))
    return np.where(inside, dist, -dist)


def depths(cache: Path) -> np.ndarray:
    """The sea floor's depth (m, positive down; 0 on land) at each cell, the mean of its sub-cells."""
    lon, lat = cells(2)
    out = terrarium(lon, lat, Z, cache)
    deep = np.maximum(-out, 0.0)
    return deep.reshape(NY, 2, NX, 2).mean(axis=(1, 3))


def terrarium(lon: np.ndarray, lat: np.ndarray, z: int, cache: Path) -> np.ndarray:
    """The elevation (m, sea floor negative) at each (lon, lat), from the Terrarium tiles at zoom `z`."""
    k = 2**z
    fx = (lon + 180) / 360 * k
    fy = (
        (1 - np.log(np.tan(np.radians(lat)) + 1 / np.cos(np.radians(lat))) / math.pi)
        / 2
        * k
    )
    out = np.zeros(lon.shape, np.float32)
    ix, iy = np.floor(fx).astype(int), np.floor(fy).astype(int)
    px = np.clip(((fx - ix) * 256).astype(int), 0, 255)
    py = np.clip(((fy - iy) * 256).astype(int), 0, 255)
    for tx in range(int(ix.min()), int(ix.max()) + 1):
        for ty in range(int(iy.min()), int(iy.max()) + 1):
            png = np.asarray(
                Image.open(
                    io.BytesIO(fetch(TILES.format(z=z, x=tx, y=ty), cache))
                ).convert("RGB")
            )
            t = png.astype(np.float32)
            h = t[..., 0] * 256 + t[..., 1] + t[..., 2] / 256 - 32768
            m = (ix == tx) & (iy == ty)
            out[m] = h[py[m], px[m]]
    return out


def island(cache: Path) -> tuple[int, int, np.ndarray]:
    """The main island's land, finer: each cell's land share (0..1), softened a little."""
    x0, y0, x1, y1 = ISLAND
    ix, iy = round((x1 - x0) / ISLAND_CELL), round((y1 - y0) / ISLAND_CELL)
    n = 4
    xs = x0 + (np.arange(ix * n) + 0.5) / n * ISLAND_CELL
    ys = y0 + (np.arange(iy * n) + 0.5) / n * ISLAND_CELL
    x, y = np.meshgrid(xs, ys)
    lat = x / KM_LAT + LAT0
    lon = y / KM_LON + LON0
    land = (terrarium(lon, lat, IZ, cache) > 0.5).astype(np.float32)
    share = land.reshape(iy, n, ix, n).mean(axis=(1, 3))
    pad = np.pad(share, 1, mode="edge")
    soft = sum(
        pad[1 + dj : 1 + dj + iy, 1 + di : 1 + di + ix] * w
        for dj, di, w in [
            (0, 0, 0.4),
            (-1, 0, 0.15),
            (1, 0, 0.15),
            (0, -1, 0.15),
            (0, 1, 0.15),
        ]
    )
    return ix, iy, np.asarray(soft, np.float32)


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    cache = Path(sys.argv[1])
    cache.mkdir(parents=True, exist_ok=True)
    sd = coast_distance(rings(cache))
    deep = depths(cache)
    deep = np.where(sd > 0, 0.0, np.maximum(deep, 20.0))
    d8 = np.clip(np.round(deep / 20.0), 0, 255).astype(np.uint8)
    s8 = np.clip(np.round(128 + 4 * sd), 0, 255).astype(np.uint8)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_bytes(d8.tobytes() + s8.tobytes())
    ix, iy, share = island(cache)
    ISLAND_OUT.write_bytes(
        np.clip(np.round(share * 255), 0, 255).astype(np.uint8).tobytes()
    )
    print(
        f"{ISLAND_OUT}: {ix} x {iy} cells; land {float(share.sum()) * ISLAND_CELL**2:.0f} km²"
    )
    print(
        f"{OUT}: {NX} x {NY} cells; land {int((sd > 0).sum())} cells; shallower than 1000 m {int(((deep < 1000) & (sd <= 0)).sum())}"
    )


if __name__ == "__main__":
    main()
