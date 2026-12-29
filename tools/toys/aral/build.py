#!/usr/bin/env python3
"""The Aral's data: the ground and the old seabed of the Aral Sea, its three basins (the North or Small Aral, and
the Large Aral's deep western and shallow eastern basins), how much of each lies under water at each level, the
passes between them, the two rivers' lower courses and the places the toy marks.

    python3 tools/toys/aral/build.py [--cache <dir>]

Writes toys/aral/data/aral.png and toys/aral/data/aral.json. Never hand-edit them; rebuild.

The ground is AWS Terrain Tiles (Mapzen's elevation tiles on the AWS Open Data registry, Terrarium encoding, zoom 8),
which over the Aral are SRTM's of February 2000: the seabed the sea had left by then is measured, to the metre, and
the water of 2000 is flat (the Large Aral at 29 m, the Small at 39 m). Under that water nothing is measured, so the
beds below it are drawn (SOURCES.md says so): each basin's floor falls away from its 2000 shore to a depth chosen
from what is reported of it (the western basin a deep trench under the Ustyurt cliff, the eastern a shallow pan,
the Small Aral a bowl), the eastern pan joined to the western only below 29 m through the strait south of the
island.

aral.png, RGBA8, W x H cells, Web Mercator (zoom 8, two tile pixels a cell), north up, the box in aral.json:
  R, G  the ground's height, (R * 256 + G) / 200 - 30 metres
  B     the basin the cell's water belongs to: 0 none (the land above the 1960 sea), 64 the Small Aral, 128 the
        western basin, 192 the eastern
  A     255

aral.json: the grid and its box, each basin's area under water (km2) at each level from 0 to 56 m in quarter metres,
the passes between basins (the highest ground on the lowest way from one to the other), the rivers' lower courses
(Natural Earth 1:10m centrelines) and the places, all in cells.
"""
import argparse
import heapq
import json
import math
import urllib.request
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / 'toys' / 'aral' / 'data'
Z = 8
TILES_X = range(169, 173)
TILES_Y = range(88, 96)
TILE = 'https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x}/{y}.png'
RIVERS = 'https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_10m_rivers_lake_centerlines.geojson'
# The box (west, east longitude; the latitude at the screen's middle row) and the phone's shape it is cut for.
WEST, EAST = 57.85, 62.15
MIDDLE = 45.0
ASPECT = 2556 / 1179
DOWN = 2
# The 1960 level (Micklin and Aladin 2008: 53 m) and the levels the tables cover.
SEA_1960 = 53.4
LEVELS = np.arange(0.0, 56.01, 0.25)
# Where each basin is surely water (lon, lat), to grow the basins from.
SEEDS = {1: (61.0, 46.3), 2: (58.45, 44.9), 3: (59.9, 45.1)}
# The drawn floors under the water of 2000 (metres of depth below that water's surface at full distance, and the
# distance in km over which the floor falls): reported maximum depths (the Aral was 69 m deep in 1960 at 53 m, so
# its floor near -16 m, in the western trench; the eastern basin a few metres; the Small Aral near 18 m at 42 m).
FLOORS = {1: (15.0, 9.0), 2: (45.0, 9.0), 3: (3.5, 12.0)}
PLACES = {
    'moynaq': (59.02, 43.77),
    'aralsk': (61.67, 46.80),
    'nukus': (59.60, 42.46),
    'kazaly': (62.10, 45.76),
    'dam': (60.793, 46.097),
}


def merc_y(lat: float) -> float:
    """Tile-pixel row of a latitude at zoom Z (from the top of the world)."""
    r = math.radians(lat)
    return (1 - math.asinh(math.tan(r)) / math.pi) / 2 * (256 << Z)


def merc_x(lon: float) -> float:
    return (lon + 180) / 360 * (256 << Z)


def lat_of(y: float) -> float:
    n = math.pi * (1 - 2 * y / (256 << Z))
    return math.degrees(math.atan(math.sinh(n)))


def fetch(url: str, path: Path) -> Path:
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        urllib.request.urlretrieve(url, path)
    return path


def mosaic(cache: Path) -> tuple[np.ndarray, int, int]:
    rows = []
    for y in TILES_Y:
        row = []
        for x in TILES_X:
            p = fetch(TILE.format(z=Z, x=x, y=y), cache / f'terrarium-{Z}-{x}-{y}.png')
            a = np.asarray(Image.open(p).convert('RGB')).astype(np.float64)
            row.append(a[..., 0] * 256 + a[..., 1] + a[..., 2] / 256 - 32768)
        rows.append(np.concatenate(row, axis=1))
    return np.concatenate(rows, axis=0), TILES_X[0] * 256, TILES_Y[0] * 256


def crop(e: np.ndarray, x0: int, y0: int) -> tuple[np.ndarray, dict]:
    """The box, two tile pixels a cell (a mean, so the metre steps soften)."""
    left = round(merc_x(WEST)) - x0
    width = round(merc_x(EAST)) - x0 - left
    width -= width % DOWN
    height = round(width * ASPECT)
    height -= height % DOWN
    top = round(merc_y(MIDDLE)) - y0 - height // 2
    assert top >= 0 and top + height <= e.shape[0], 'the tiles do not cover the box'
    c = e[top:top + height, left:left + width]
    c = c.reshape(height // DOWN, DOWN, width // DOWN, DOWN).mean(axis=(1, 3))
    box = {
        'x0': left + x0, 'y0': top + y0, 'cell': DOWN, 'zoom': Z,
        'west': WEST, 'east': EAST, 'north': lat_of(top + y0), 'south': lat_of(top + y0 + height),
    }
    return c, box


def cell_of(box: dict, lon: float, lat: float) -> list[float]:
    return [(merc_x(lon) - box['x0']) / box['cell'], (merc_y(lat) - box['y0']) / box['cell']]


def distance(mask: np.ndarray) -> np.ndarray:
    """Each True cell's distance (cells) to the nearest False one: a two-pass chamfer."""
    big = 1e9
    d = np.where(mask, big, 0.0)
    h, w = d.shape
    s2 = math.sqrt(2)
    for y in range(h):
        row = d[y]
        if y > 0:
            up = d[y - 1]
            row = np.minimum(row, up + 1)
            row[1:] = np.minimum(row[1:], up[:-1] + s2)
            row[:-1] = np.minimum(row[:-1], up[1:] + s2)
        for x in range(1, w):
            row[x] = min(row[x], row[x - 1] + 1)
        d[y] = row
    for y in range(h - 1, -1, -1):
        row = d[y]
        if y < h - 1:
            dn = d[y + 1]
            row = np.minimum(row, dn + 1)
            row[1:] = np.minimum(row[1:], dn[:-1] + s2)
            row[:-1] = np.minimum(row[:-1], dn[1:] + s2)
        for x in range(w - 2, -1, -1):
            row[x] = min(row[x], row[x + 1] + 1)
        d[y] = row
    return d


def grow(e: np.ndarray, seeds: dict[int, tuple[int, int]]) -> np.ndarray:
    """The basins: every cell under the 1960 sea joined to the seed it floods from first (a priority flood)."""
    h, w = e.shape
    label = np.zeros((h, w), np.uint8)
    q: list[tuple[float, int, int, int]] = []
    for b, (x, y) in seeds.items():
        heapq.heappush(q, (float(e[y, x]), b, x, y))
    while q:
        z, b, x, y = heapq.heappop(q)
        if label[y, x]:
            continue
        label[y, x] = b
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            nx, ny = x + dx, y + dy
            if 0 <= nx < w and 0 <= ny < h and not label[ny, nx] and e[ny, nx] < SEA_1960:
                heapq.heappush(q, (max(z, float(e[ny, nx])), b, nx, ny))
    return label


def passes(e: np.ndarray, label: np.ndarray) -> dict[str, float]:
    """For each pair of basins, the lowest height at which their waters join (the higher of two touching cells)."""
    out: dict[str, float] = {}
    for a, b in ((1, 2), (1, 3), (2, 3)):
        best = math.inf
        for sa, sb in ((label[:, :-1], label[:, 1:]), (label[:-1, :], label[1:, :])):
            ea = e[:, :-1] if sa.shape[1] < e.shape[1] else e[:-1, :]
            eb = e[:, 1:] if sb.shape[1] < e.shape[1] else e[1:, :]
            touch = ((sa == a) & (sb == b)) | ((sa == b) & (sb == a))
            if touch.any():
                best = min(best, float(np.maximum(ea, eb)[touch].min()))
        out[f'{a}{b}'] = best if math.isfinite(best) else 99.0
    return out


def floors(e: np.ndarray, box: dict) -> np.ndarray:
    """The ground with drawn floors under the flat water of 2000 (SOURCES.md): which flat sheet each cell is under
    decides its basin's floor."""
    e = e.copy()
    km = cell_km(box, e.shape[0])
    for level, basins in ((29.0, (2, 3)), (39.0, (1,))):
        flat = np.abs(e - level) < 0.3
        d = distance(flat) * km[:, None]
        for b in basins:
            depth, reach = FLOORS[b]
            zone = flat & side(e.shape, box, b)
            fall = depth * (1 - np.exp(-d / reach))
            e[zone] = level - 0.3 - fall[zone]
    return e


def side(shape: tuple[int, int], box: dict, basin: int) -> np.ndarray:
    """Which part of the Large Aral's water of 2000 a drawn floor belongs to: west of the line along Vozrozhdeniya
    (Barsakelmes) island the western trench, east of it the eastern pan; the Small Aral is all its own."""
    h, w = shape
    if basin == 1:
        return np.ones(shape, bool)
    yy, xx = np.mgrid[0:h, 0:w]
    # the island's spine, from its north tip to the strait south of it (lon, lat)
    (ax, ay), (bx, by) = (cell_of(box, 59.05, 45.55), cell_of(box, 58.95, 44.0))
    t = (yy - ay) / (by - ay)
    line = ax + (bx - ax) * np.clip(t, 0, 1)
    west = xx < line
    return west if basin == 2 else ~west


def cell_km(box: dict, rows: int) -> np.ndarray:
    """A cell's side in km, by row (Web Mercator shrinks with the cosine of latitude)."""
    world = 40075.016686
    lat = np.array([lat_of(box['y0'] + (r + 0.5) * box['cell']) for r in range(rows)])
    return world * np.cos(np.radians(lat)) / (256 << Z) * box['cell']


def rivers(cache: Path, box: dict, shape: tuple[int, int]) -> dict[str, list[list[float]]]:
    """Each river's lower course, from where it enters the box to its old mouth, in cells (the longest run of
    each river's lines inside a margin round the box), thinned to a point every few cells."""
    data = json.loads(fetch(RIVERS, cache / 'ne_10m_rivers_lake_centerlines.geojson').read_text())
    h, w = shape
    out = {}
    for key, name in (('amu', 'Amu  Darya'), ('syr', 'Syr  Darya')):
        best: list[list[float]] = []
        for f in data['features']:
            p = f['properties']
            if p.get('name') != name or p.get('featurecla') != 'River':
                continue
            for line in f['geometry']['coordinates']:
                run: list[list[float]] = []
                for lon, lat in line:
                    c = cell_of(box, lon, lat)
                    inside = -40 <= c[0] <= w + 40 and -40 <= c[1] <= h + 40
                    if inside:
                        run.append(c)
                    elif run:
                        best = max(best, run, key=len)
                        run = []
                best = max(best, run, key=len)
        thin = [best[0]]
        for c in best[1:]:
            if math.dist(c, thin[-1]) >= 4.0:
                thin.append(c)
        out[key] = [[round(v, 1) for v in c] for c in thin]
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument('--cache', type=Path, default=Path('/tmp/aral-cache'))
    args = ap.parse_args()
    raw, x0, y0 = mosaic(args.cache)
    ground, box = crop(raw, x0, y0)
    e = floors(ground, box)
    h, w = e.shape
    seeds = {b: tuple(round(v) for v in cell_of(box, *ll)) for b, ll in SEEDS.items()}
    label = grow(e, seeds)  # type: ignore[arg-type] -- seeds are rounded ints; pyright reads round() over a tuple as floats
    km = cell_km(box, h)
    area = (km ** 2)[:, None] * np.ones((1, w))
    tables = {}
    for b in (1, 2, 3):
        z = e[label == b]
        a = area[label == b]
        order = np.argsort(z)
        cum = np.cumsum(a[order])
        idx = np.searchsorted(z[order], LEVELS)
        tables[str(b)] = [round(float(cum[i - 1]) if i > 0 else 0.0, 1) for i in idx]
    enc = np.clip(np.round((e + 30) * 200), 0, 65535).astype(np.uint32)
    img = np.zeros((h, w, 4), np.uint8)
    img[..., 0] = enc >> 8
    img[..., 1] = enc & 255
    img[..., 2] = label * 64
    img[..., 3] = 255
    OUT.mkdir(parents=True, exist_ok=True)
    Image.fromarray(img, 'RGBA').save(OUT / 'aral.png', optimize=True)
    meta = {
        '_': 'Built by tools/toys/aral/build.py; never hand-edit.',
        'grid': [w, h],
        'box': {k: round(v, 5) if isinstance(v, float) else v for k, v in box.items()},
        'km': [round(float(km[0]), 4), round(float(km[-1]), 4)],
        'levels': [float(LEVELS[0]), float(LEVELS[1] - LEVELS[0]), len(LEVELS)],
        'area': tables,
        'passes': passes(e, label),
        'rivers': rivers(args.cache, box, (h, w)),
        'places': {k: [round(v, 1) for v in cell_of(box, *ll)] for k, ll in PLACES.items()},
    }
    (OUT / 'aral.json').write_text(json.dumps(meta, separators=(',', ':')) + '\n')
    vol = {b: sum(float(x) for x in tables[b][: int(SEA_1960 / 0.25)]) * 0.25 / 1000 for b in tables}
    print('grid', w, h, 'passes', meta['passes'], '1960 km3', {b: round(v) for b, v in vol.items()},
          'area 1960 km2', {b: tables[b][int(SEA_1960 / 0.25)] for b in tables})


if __name__ == '__main__':
    main()
