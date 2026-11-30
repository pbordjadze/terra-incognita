#!/usr/bin/env python3
"""The Quake's data: the ground of the Los Angeles basin and the shaking 26,916 people reported from the M5.0
earthquake under Santa Monica Bay on November 28, 2026 (USGS event ci41581136), on one equirectangular sheet.

    python3 tools/toys/quake/build.py [--cache <dir>]

Writes toys/quake/data/la.png and toys/quake/data/quake.json. Never hand-edit them; rebuild.

la.png, RGBA8, BOX below (west, south, east, north; north at the top), W x H texels:
  R  the ground's height: log(1 + metres / 40) / log(1 + 3000 / 40) (low hills count), sea 0, softened over
     1.2 texels (AWS Terrain Tiles, Terrarium encoding, zoom 10:
     SRTM and others, via Mapzen's elevation tiles on the AWS Open Data registry)
  G  the night's lights (NASA VIIRS Black Marble, 2016, through NASA GIBS' WMS), 0..1, softened over 1.6
     texels (its 500 m pixels would step the lines)
  B  the shaking where people felt it: peak ground velocity from the Did You Feel It? intensities (1 km
     cells, weighted by responses, smoothed 2.5 km; where no one answered, the median at that distance),
     through Worden et al. 2012's MMI to PGV, as log10(cm/s) mapped -1.5..1.5 onto 0..1
  A  the same from distance alone: the median intensity of all reports at that hypocentral distance
     (USGS's binned medians), through the same conversion

site.png, RGBA8, the same texels: B and A of la.png at 16 bits, (R high, G low) and (B high, A low).

quake.json: the box, the origin the toy measures from (the November 28 epicentre, as la.png's shaking is that
quake's), the basin's great earthquakes of the last century that the toy plays when left alone (USGS ComCat, by
event id; each with its fault's rough strike, from the literature: SOURCES.md), and the November 28 ShakeAlert
message's delay (the shake-alert product).

    python3 tools/toys/quake/build.py --meta-only   rewrites quake.json alone, leaving the sheets as they are
"""
import argparse
import io
import json
import math
import urllib.request
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / 'toys' / 'quake' / 'data'
BOX = (-119.40, 33.30, -117.30, 34.60)
W, H = 1024, 768
EVENT = 'ci41581136'
COMCAT = 'https://earthquake.usgs.gov/fdsnws/event/1/query'
DYFI = 'https://earthquake.usgs.gov/product/dyfi/ci41581136/us/1795900482174/'
ALERT = 'https://earthquake.usgs.gov/product/shake-alert/ew1795887030/ew/1795887279000/summary.json'
TILES = 'https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x}/{y}.png'
GIBS = ('https://gibs.earthdata.nasa.gov/wms/epsg4326/best/wms.cgi?SERVICE=WMS&REQUEST=GetMap&VERSION=1.3.0'
        '&LAYERS=VIIRS_Black_Marble&CRS=EPSG:4326&BBOX={s},{w},{n},{e}&WIDTH={W}&HEIGHT={H}&FORMAT=image/png'
        '&TIME=2016-01-01&STYLES=')
Z = 10


def fetch(url: str, cache: Path) -> bytes:
    name = cache / ''.join(c if c.isalnum() else '_' for c in url)[-180:]
    if name.exists():
        return name.read_bytes()
    req = urllib.request.Request(url, headers={'User-Agent': 'terra-incognita data build'})
    with urllib.request.urlopen(req, timeout=60) as r:
        data = r.read()
    name.write_bytes(data)
    return data


def grid() -> tuple[np.ndarray, np.ndarray]:
    """Each texel's centre (lon, lat)."""
    w, s, e, n = BOX
    lon = w + (np.arange(W) + 0.5) / W * (e - w)
    lat = n - (np.arange(H) + 0.5) / H * (n - s)
    return np.meshgrid(lon, lat)


def heights(cache: Path) -> np.ndarray:
    lon, lat = grid()
    k = 2 ** Z
    fx = (lon + 180) / 360 * k
    fy = (1 - np.log(np.tan(np.radians(lat)) + 1 / np.cos(np.radians(lat))) / math.pi) / 2 * k
    out = np.zeros((H, W), np.float32)
    tiles: dict[tuple[int, int], np.ndarray] = {}
    for tx in range(int(fx.min()), int(fx.max()) + 1):
        for ty in range(int(fy.min()), int(fy.max()) + 1):
            png = np.asarray(Image.open(io.BytesIO(fetch(TILES.format(z=Z, x=tx, y=ty), cache))).convert('RGB'))
            png = png.astype(np.float32)
            tiles[(tx, ty)] = png[..., 0] * 256 + png[..., 1] + png[..., 2] / 256 - 32768
    ix, iy = np.floor(fx).astype(int), np.floor(fy).astype(int)
    px = np.clip(((fx - ix) * 256).astype(int), 0, 255)
    py = np.clip(((fy - iy) * 256).astype(int), 0, 255)
    for (tx, ty), t in tiles.items():
        m = (ix == tx) & (iy == ty)
        out[m] = t[py[m], px[m]]
    return out


def lights(cache: Path) -> np.ndarray:
    w, s, e, n = BOX
    png = fetch(GIBS.format(w=w, s=s, e=e, n=n, W=W, H=H), cache)
    img = np.asarray(Image.open(io.BytesIO(png)).convert('L')).astype(np.float32) / 255
    return img


def hypo_km(lon: np.ndarray, lat: np.ndarray, q: dict) -> np.ndarray:
    kx = 111.32 * math.cos(math.radians(q['lat']))
    dx, dy = (lon - q['lon']) * kx, (lat - q['lat']) * 111.32
    return np.sqrt(dx * dx + dy * dy + q['depth_km'] ** 2)


def pgv(mmi: np.ndarray) -> np.ndarray:
    """Worden, Gerstenberger, Rhoades & Wald (2012), BSSA 102(1), MMI to PGV (cm/s): MMI = c1 + c2 log10 PGV
    below MMI t2 = 4.56, c3 + c4 log10 PGV above, with c1..c4 = 3.78, 1.47, 2.89, 3.16; inverted."""
    lo = (mmi - 3.78) / 1.47
    hi = (mmi - 2.89) / 3.16
    return np.where(mmi < 4.56, lo, hi)  # log10 PGV


def blur(a: np.ndarray, sigma: float) -> np.ndarray:
    r = int(sigma * 3)
    k = np.exp(-0.5 * (np.arange(-r, r + 1) / sigma) ** 2)
    k /= k.sum()
    a = np.apply_along_axis(lambda v: np.convolve(v, k, 'same'), 0, a)
    return np.apply_along_axis(lambda v: np.convolve(v, k, 'same'), 1, a)


def shaking(cache: Path, q: dict) -> tuple[np.ndarray, np.ndarray]:
    lon, lat = grid()
    att = json.loads(fetch(DYFI + 'dyfi_plot_atten.json', cache))
    med = next(d for d in att['datasets'] if d['class'] == 'median')['data']
    mx, my = np.array([p['x'] for p in med]), np.array([p['y'] for p in med])
    r = hypo_km(lon, lat, q)
    alone = np.interp(np.log(r), np.log(mx), my)
    cells = json.loads(fetch(DYFI + 'dyfi_geo_1km.geojson', cache))['features']
    acc, wt = np.zeros((H, W), np.float32), np.zeros((H, W), np.float32)
    w, s, e, n = BOX
    for c in cells:
        ring = np.array(c['geometry']['coordinates'][0])
        cx, cy = ring[:, 0].mean(), ring[:, 1].mean()
        i, j = int((n - cy) / (n - s) * H), int((cx - w) / (e - w) * W)
        if 0 <= i < H and 0 <= j < W:
            k = min(c['properties']['nresp'], 30)
            acc[i, j] += c['properties']['cdi'] * k
            wt[i, j] += k
    km_px = (n - s) * 111.32 / H
    sig = 2.5 / km_px
    acc, wt = blur(acc, sig), blur(wt, sig)
    # where few answered, lean on the distance median
    trust = wt / (wt + 0.02)
    seen = np.where(wt > 0, acc / np.maximum(wt, 1e-9), alone) * trust + alone * (1 - trust)
    def enc(m: np.ndarray) -> np.ndarray:
        return np.clip((pgv(m) + 1.5) / 3.0, 0, 1)
    return enc(seen), enc(alone)


# the basin's great quakes, in the order the toy plays them: ComCat id, the name it goes by, its year, and its
# fault's strike in degrees east of north (rough; the toy tears each both ways along it: SOURCES.md)
HISTORY = (
    ('ci3144585', 'Northridge', 1994, 122.0),
    ('ci3359741', 'Long Beach', 1933, 320.0),
    ('ci731691', 'Whittier Narrows', 1987, 280.0),
    ('ci3347678', 'San Fernando', 1971, 290.0),
    (EVENT, 'Santa Monica Bay', 2026, 290.0),
)


def meta(cache: Path) -> dict:
    hist = []
    for eid, name, year, strike in HISTORY:
        f = json.loads(fetch(f'{COMCAT}?format=geojson&eventid={eid}', cache))
        lo, la, d = f['geometry']['coordinates']
        hist.append({'id': eid, 'name': name, 'year': year, 'lon': round(lo, 5), 'lat': round(la, 5),
                     'depth_km': round(d, 2), 'mag': round(f['properties']['mag'], 2), 'strike': strike})
    origin = next(h for h in hist if h['id'] == EVENT)
    alert = json.loads(fetch(ALERT, cache))
    issued = alert['properties']['announcement']  # "Reviewed: ShakeAlert Message issued at 2026-11-28 17:30:34.5 UTC."
    hhmmss = issued.split(' at ')[1].split()[1]
    delay = round(float(hhmmss.split(':')[2]) - 29.73 + 60 * (int(hhmmss.split(':')[1]) - 30), 1)
    return {
        '_': 'Built by tools/toys/quake/build.py; never hand-edit. Sources: SOURCES.md.',
        'box': BOX, 'size': [W, H], 'origin': {'lon': origin['lon'], 'lat': origin['lat'],
                                              'depth_km': origin['depth_km']},
        'history': hist, 'alert_s': delay,
        'pgv_encoding': 'log10(cm/s) = value * 3 - 1.5',
        'felt_reports': 26916,
    }


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument('--cache', default=str(ROOT / 'toys' / 'build' / 'quake-cache'))
    ap.add_argument('--meta-only', action='store_true', help='rewrite quake.json alone')
    a = ap.parse_args()
    cache = Path(a.cache)
    cache.mkdir(parents=True, exist_ok=True)
    m = meta(cache)
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / 'quake.json').write_text(json.dumps(m, indent=1) + '\n')
    print(f'quake.json: {len(m["history"])} quakes; alert at {m["alert_s"]} s')
    if a.meta_only:
        return
    h = heights(cache)
    land = np.clip(h, 0, None)
    r = blur(np.log1p(land / 40.0) / np.log1p(3000 / 40.0), 1.2)
    g = blur(lights(cache), 1.6)
    b, al = shaking(cache, m['origin'])
    rgba = np.stack([r, g, b, al], -1)
    Image.fromarray((np.clip(rgba, 0, 1) * 255 + 0.5).astype(np.uint8), 'RGBA').save(OUT / 'la.png', optimize=True)
    # the shaking again at 16 bits a value (8 would step the waves' phase on soft ground): high, low bytes
    def split(x: np.ndarray) -> list[np.ndarray]:
        n = np.round(np.clip(x, 0, 1) * 65535).astype(np.uint32)
        return [(n >> 8).astype(np.uint8), (n & 255).astype(np.uint8)]
    site = np.stack(split(b) + split(al), -1)
    Image.fromarray(site, 'RGBA').save(OUT / 'site.png', optimize=True)
    print(f'la.png {W}x{H}; height max {h.max():.0f} m; shaking B {b.min():.2f}..{b.max():.2f}')


if __name__ == '__main__':
    main()
