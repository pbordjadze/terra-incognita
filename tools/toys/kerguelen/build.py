#!/usr/bin/env python3
"""Builds the Kerguelen toy's sea (toys/kerguelen/data/sea.bin) from public sources.

    python3 tools/toys/kerguelen/build.py <cache-dir>

The grid is the toy's own: 4 km cells on a local flat map of the sea round the Kerguelen Islands, turned so
that the current runs down the phone (east is down, north to the right). Column i runs from 55 S (left) to
45 S (right), row j from 65 E (top) to 93 E (bottom); a degree of longitude is taken at 50 S.

  sea.bin     NX * NY bytes of depth (the sea floor's, 20 m a step, 0 on land, 255 at 5100 m or deeper),
            then NX * NY bytes of the signed distance to the coast (128 + 4 per km, land positive,
            clipped to +-31 km), both row by row from the top.
  island.bin  the main island drawn finer: IX * IY bytes of how much of each 0.5 km cell is land (0..255;
              specks under SPECK_KM2 left out, softened over a cell or so), row by row from the top, over the
              box ISLAND (km on the toy's map: x0, y0, x1, y1); then its coast as closed rings traced round
              that at one half (marching squares, rounded): a u32 count of rings, and for each a u32 count of
              points and that many (x, y) f32 km on the toy's map, all little-endian. From the Terrarium tiles at zoom 9 (about 0.2 km a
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
# land or lakes smaller than this (km²) are left out of the island's drawing
SPECK_KM2 = 4.0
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


def blur(a: np.ndarray, times: int) -> np.ndarray:
    """A small softening, `times` over."""
    for _ in range(times):
        p = np.pad(a, 1, mode="edge")
        a = (
            p[1:-1, 1:-1] * 4 + p[:-2, 1:-1] + p[2:, 1:-1] + p[1:-1, :-2] + p[1:-1, 2:]
        ) / 8
    return a


def components(mask: np.ndarray) -> tuple[np.ndarray, list[int]]:
    """Each cell's 4-connected component of `mask`'s value, and each component's size."""
    h, w = mask.shape
    label = np.full((h, w), -1, np.int64)
    sizes: list[int] = []
    flat = mask.ravel()
    lab = label.ravel()
    for start in range(h * w):
        if lab[start] >= 0:
            continue
        v = flat[start]
        n = len(sizes)
        lab[start] = n
        todo = [start]
        count = 0
        while todo:
            k = todo.pop()
            count += 1
            j, i = divmod(k, w)
            for q, ok in (
                (k - 1, i > 0),
                (k + 1, i < w - 1),
                (k - w, j > 0),
                (k + w, j < h - 1),
            ):
                if ok and lab[q] < 0 and flat[q] == v:
                    lab[q] = n
                    todo.append(q)
        sizes.append(count)
    return label, sizes


def clean(mask: np.ndarray, least: int) -> np.ndarray:
    """`mask` without its specks: land smaller than `least` cells goes, and so do lakes as small."""
    label, sizes = components(mask)
    small = np.array(sizes) < least
    return np.where(small[label], ~mask, mask)


# marching squares: for each corner case (bits: top-left 1, top-right 2, bottom-right 4, bottom-left 8),
# the pairs of edges (0 top, 1 right, 2 bottom, 3 left) a contour joins; the saddles (5, 10) by their centre
CASES: dict[int, list[tuple[int, int]]] = {
    1: [(3, 0)],
    2: [(0, 1)],
    3: [(3, 1)],
    4: [(1, 2)],
    6: [(0, 2)],
    7: [(3, 2)],
    8: [(2, 3)],
    9: [(0, 2)],
    11: [(1, 2)],
    12: [(3, 1)],
    13: [(0, 1)],
    14: [(3, 0)],
}


def contours(f: np.ndarray, level: float) -> list[list[tuple[float, float]]]:
    """The closed rings (column, row; cell centres at whole numbers) where `f`, padded with 0, crosses `level`."""
    f = np.pad(f, 1)
    h, w = f.shape
    up = f >= level
    links: dict[tuple[int, int, int], list[tuple[int, int, int]]] = {}

    def edge(i: int, j: int, e: int) -> tuple[int, int, int]:
        # an edge's key: (0 across, i, j) from corner (i, j) to (i + 1, j); (1 down, i, j) to (i, j + 1)
        return [(0, i, j), (1, i + 1, j), (0, i, j + 1), (1, i, j)][e]

    for j in range(h - 1):
        for i in range(w - 1):
            c = (
                int(up[j, i])
                | int(up[j, i + 1]) << 1
                | int(up[j + 1, i + 1]) << 2
                | int(up[j + 1, i]) << 3
            )
            if c in (5, 10):
                centre = f[j : j + 2, i : i + 2].mean() >= level
                pairs = (
                    [(0, 1), (2, 3)] if (c == 5) == bool(centre) else [(3, 0), (1, 2)]
                )
            else:
                pairs = CASES.get(c, [])
            for a, b in pairs:
                ea, eb = edge(i, j, a), edge(i, j, b)
                links.setdefault(ea, []).append(eb)
                links.setdefault(eb, []).append(ea)

    def point(e: tuple[int, int, int]) -> tuple[float, float]:
        d, i, j = e
        i2, j2 = (i + 1, j) if d == 0 else (i, j + 1)
        a, b = f[j, i], f[j2, i2]
        t = float((level - a) / (b - a)) if b != a else 0.5
        return (i + (i2 - i) * t - 1, j + (j2 - j) * t - 1)

    rings = []
    seen: set[tuple[int, int, int]] = set()
    for start in links:
        if start in seen:
            continue
        ring = [start]
        seen.add(start)
        prev, at = start, links[start][0]
        while at != start and at not in seen:
            seen.add(at)
            ring.append(at)
            nxt = [q for q in links[at] if q != prev]
            prev, at = at, (nxt[0] if nxt else start)
        if len(ring) > 3:
            rings.append([point(e) for e in ring])
    return rings


def smoothed(ring: list[tuple[float, float]], gap: float) -> list[tuple[float, float]]:
    """A ring rounded (Chaikin, twice) and thinned to points about `gap` apart."""
    for _ in range(2):
        out = []
        for (ax, ay), (bx, by) in zip(ring, ring[1:] + ring[:1], strict=True):
            out += [
                (0.75 * ax + 0.25 * bx, 0.75 * ay + 0.25 * by),
                (0.25 * ax + 0.75 * bx, 0.25 * ay + 0.75 * by),
            ]
        ring = out
    kept = [ring[0]]
    for p in ring[1:]:
        if math.hypot(p[0] - kept[-1][0], p[1] - kept[-1][1]) >= gap:
            kept.append(p)
    return kept


def island(cache: Path) -> tuple[int, int, np.ndarray, list[list[tuple[float, float]]]]:
    """The main island's land, finer: each cell's land share (0..1, softened, its specks gone), and its
    coast as closed rings (km on the toy's map)."""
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
    least = round(SPECK_KM2 / ISLAND_CELL**2)
    soft = blur(clean(share >= 0.5, least).astype(np.float32), 2)
    soft = blur(clean(soft >= 0.5, least).astype(np.float32), 1)
    rings = [
        [
            (x0 + (c + 0.5) * ISLAND_CELL, y0 + (r + 0.5) * ISLAND_CELL)
            for c, r in smoothed(ring, 2.2)
        ]
        for ring in contours(soft, 0.5)
    ]
    return ix, iy, np.asarray(soft, np.float32), [r for r in rings if len(r) >= 4]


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
    ix, iy, share, coast = island(cache)
    head = np.array([len(coast)], "<u4").tobytes()
    body = b"".join(
        np.array([len(r)], "<u4").tobytes() + np.array(r, "<f4").tobytes()
        for r in coast
    )
    ISLAND_OUT.write_bytes(
        np.clip(np.round(share * 255), 0, 255).astype(np.uint8).tobytes() + head + body
    )
    print(f"{ISLAND_OUT}: {len(coast)} rings, {sum(len(r) for r in coast)} points")
    print(
        f"{ISLAND_OUT}: {ix} x {iy} cells; land {float(share.sum()) * ISLAND_CELL**2:.0f} km²"
    )
    print(
        f"{OUT}: {NX} x {NY} cells; land {int((sd > 0).sum())} cells; shallower than 1000 m {int(((deep < 1000) & (sd <= 0)).sum())}"
    )


if __name__ == "__main__":
    main()
