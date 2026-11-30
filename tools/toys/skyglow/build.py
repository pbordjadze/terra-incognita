#!/usr/bin/env python3
"""Skyglow's data: Flagstaff, Arizona, seen from the south, the eye raised over the pines seven kilometres south
of downtown and looking north over the whole town to the San Francisco Peaks, with the sky over them. (No hill
south of town stands that high: the ground there is a plateau within some 60 m of the town's. The eye is lifted
so the town spreads below it, as from a rise; the directions it sees are true from that point.)

    python3 tools/toys/skyglow/build.py [--cache <dir>]

Writes, under toys/skyglow/data/ (never hand-edit them; rebuild):

land.png, RGBA8: what the eye at VIEW sees below the sky, a panorama of view directions, azimuth AZ0 - AZ_HALF
  .. AZ0 + AZ_HALF across (west to east, left to right) and altitude ALT_TOP at the top down to ALT_BOTTOM, in
  equal degrees (LAND_W x LAND_H texels). From the AWS Terrain Tiles (Terrarium encoding, zoom 12: SRTM and
  others, through Mapzen's elevation tiles on the AWS Open Data registry), the eye RAISE metres over the
  ground there, the Earth's curve and refraction (k = 0.13) counted.
    R, G  how far the ground is along that ray, (R * 256 + G) / 65535 * MAX_KM km; 0 where the ray finds sky
    B     how squarely the ground there faces up (its normal's height, 0..1, from 0.5 to 1 mapped onto 0..255)
    A     255 where the ray finds ground, 0 where it finds sky, softened over a texel along the skyline

sky.png, RGB8: the Milky Way's light, without the bright stars, in right ascension and declination
  (equirectangular, RA 0h at the left increasing to the right, declination +90 at the top down to DEC_MIN), from
  NASA's Deep Star Maps 2020 (NASA/Goddard Space Flight Center Scientific Visualization Studio; Gaia DR2:
  ESA/Gaia/DPAC), its 4k OpenEXR (linear half floats) averaged down to SKY_W x SKY_H. Each channel as
  (log10(v) - LOG_LO) / (LOG_HI - LOG_LO), in the map's own linear units (SOURCES.md says how they are scaled
  to surface brightness).

skyglow.json:
  view     the eye: lon, lat, its height (m), the camera's azimuth az0 (degrees east of north)
  sky      the sky's clock: the local sidereal time (hours) the toy opens at, the latitude
  stars    the Yale Bright Star Catalogue, 5th revised edition (Hoffleit & Warren 1991, through NASA HEASARC's
           heasarc_bsc5p table), every star north of DEC_MIN to V 6.5: [RA deg, Dec deg, V, B-V]
  lamps    the town's lights, in metres from the eye (x east, y north, z up): [x, y, z, kind, group, seen]
           kind 0 a street light (along OpenStreetMap's roads, by class), 1 a mapped street lamp, 2 a window (a
           building's centre), 3 a floodlight on a sports pitch, 4 a parking-lot light (a shop's or works'
           land); seen 1 if no ground stands between the eye and it
  groups   the lights gathered by GROUP_M squares: [x, y, z, lamps]; a group is one switch in the toy
  roads    the main roads (motorway, trunk, primary) in town as polylines [[x, y, z, seen], ...] for the cars
  The lights' places are OpenStreetMap's (© OpenStreetMap contributors, ODbL), through the Overpass API.
"""
import argparse
import gzip
import io
import json
import math
import struct
import urllib.parse
import urllib.request
import zlib
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / 'toys' / 'skyglow' / 'data'

# the point south of town the eye stands over, on the line from Humphreys Peak through downtown, and how high
EYE_AT = (-111.648, 35.130)
RAISE = 450.0
AZ0 = 2.0
AZ_HALF = 50.0
ALT_TOP, ALT_BOTTOM = 16.0, -44.0
LAND_W, LAND_H = 1000, 600
MAX_KM = 60.0
R_EARTH = 6371000.0
REFRACTION = 0.13

DEC_MIN = -50.0
SKY_W, SKY_H = 2048, 800
LOG_LO, LOG_HI = -3.4, -0.2

# the night the toy opens on: 2026-03-16 at midnight MST (UTC-7), the winter Milky Way low along the north over the Peaks
NIGHT_UTC = (2026, 3, 16, 7, 0)

GROUP_M = 800.0
TOWN_TOP_M = 2350.0
REACH_M = 15000.0

TILES = 'https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x}/{y}.png'
Z = 12
DEM_BOX = (-111.86, 35.04, -111.36, 35.46)  # west, south, east, north
BSC = 'https://heasarc.gsfc.nasa.gov/FTP/heasarc/dbase/tdat_files/heasarc_bsc5p.tdat.gz'
MW = 'https://svs.gsfc.nasa.gov/vis/a000000/a004800/a004851/milkyway_2020_4k.exr'
OVERPASS = 'https://maps.mail.ru/osm/tools/overpass/api/interpreter'
OSM_BOX = (35.10, -111.76, 35.29, -111.50)  # south, west, north, east

# street lights along a road, one each this many metres, by its class (none along a motorway between exits)
SPACING = {'trunk': 45, 'primary': 45, 'motorway_link': 40, 'trunk_link': 40, 'primary_link': 40,
           'secondary': 55, 'tertiary': 70, 'unclassified': 140, 'residential': 120, 'service': 110}


def fetch(url: str, cache: Path, data: bytes | None = None) -> bytes:
    key = url + (data.decode('utf-8', 'replace') if data else '')
    name = cache / (''.join(c if c.isalnum() else '_' for c in key)[-120:] + f'_{zlib.crc32(key.encode()):08x}')
    if name.exists():
        return name.read_bytes()
    req = urllib.request.Request(url, data=data, headers={'User-Agent': 'terra-incognita data build'})
    with urllib.request.urlopen(req, timeout=300) as r:
        body = r.read()
    name.write_bytes(body)
    return body


# --- the ground ------------------------------------------------------------------------------------------------

class Dem:
    """The Terrarium tiles over DEM_BOX, mosaicked, sampled bilinearly by longitude and latitude."""

    def __init__(self, cache: Path):
        w, s, e, n = DEM_BOX
        self.x0, self.y0 = (int(v) for v in self.tile(w, n))
        x1, y1 = (int(v) for v in self.tile(e, s))
        rows = []
        for ty in range(self.y0, y1 + 1):
            row = []
            for tx in range(self.x0, x1 + 1):
                png = Image.open(io.BytesIO(fetch(TILES.format(z=Z, x=tx, y=ty), cache))).convert('RGB')
                a = np.asarray(png).astype(np.float64)
                row.append(a[..., 0] * 256 + a[..., 1] + a[..., 2] / 256 - 32768)
            rows.append(np.concatenate(row, 1))
        self.h = np.concatenate(rows, 0)

    @staticmethod
    def tile(lon, lat):
        k = 2 ** Z
        x = (np.asarray(lon) + 180) / 360 * k
        y = (1 - np.arcsinh(np.tan(np.radians(lat))) / math.pi) / 2 * k
        return x, y

    def at(self, lon, lat) -> np.ndarray:
        x, y = self.tile(lon, lat)
        x = np.clip((x - self.x0) * 256 - 0.5, 0, self.h.shape[1] - 2)
        y = np.clip((y - self.y0) * 256 - 0.5, 0, self.h.shape[0] - 2)
        i, j = np.floor(y).astype(int), np.floor(x).astype(int)
        fy, fx = y - i, x - j
        h = self.h
        return (h[i, j] * (1 - fx) * (1 - fy) + h[i, j + 1] * fx * (1 - fy)
                + h[i + 1, j] * (1 - fx) * fy + h[i + 1, j + 1] * fx * fy)


class Frame:
    """Metres from the eye: x east, y north (a local tangent plane; the curve is put back in `drop`)."""

    def __init__(self, lon0: float, lat0: float):
        self.lon0, self.lat0 = lon0, lat0
        self.kx = 111320.0 * math.cos(math.radians(lat0))
        self.ky = 110574.0

    def xy(self, lon, lat):
        return (np.asarray(lon) - self.lon0) * self.kx, (np.asarray(lat) - self.lat0) * self.ky

    def lonlat(self, x, y):
        return self.lon0 + np.asarray(x) / self.kx, self.lat0 + np.asarray(y) / self.ky


def drop(d):
    """How far the ground falls below the eye's level plane at distance d (m), the Earth's curve less refraction."""
    return np.asarray(d) ** 2 / (2 * R_EARTH) * (1 - REFRACTION)


def the_eye(dem: Dem) -> tuple[float, float, float]:
    """The eye: RAISE metres over the ground at EYE_AT."""
    return EYE_AT[0], EYE_AT[1], float(dem.at(EYE_AT[0], EYE_AT[1])) + RAISE


def land(dem: Dem, frame: Frame, eye_z: float) -> np.ndarray:
    """The panorama of where each view ray meets the ground (land.png's layout, the module's docstring)."""
    az = np.radians(AZ0 - AZ_HALF + (np.arange(LAND_W) + 0.5) / LAND_W * 2 * AZ_HALF)
    alt = ALT_TOP - (np.arange(LAND_H) + 0.5) / LAND_H * (ALT_TOP - ALT_BOTTOM)
    d = np.geomspace(20.0, MAX_KM * 1000.0, 1400)
    out = np.zeros((LAND_H, LAND_W, 4), np.uint8)
    for c in range(LAND_W):
        x, y = np.sin(az[c]) * d, np.cos(az[c]) * d
        lon, lat = frame.lonlat(x, y)
        z = dem.at(lon, lat) - eye_z - drop(d)
        ang = np.degrees(np.arctan2(z, d))
        top = np.maximum.accumulate(ang)
        # the first sample along the ray whose ground stands at or above each altitude
        k = np.searchsorted(top, alt, side='left')
        hit = k < len(d)
        kk = np.clip(k, 1, len(d) - 1)
        # between the sample before and this one, where the ray crosses the ground
        a0, a1 = top[kk - 1], top[kk]
        f = np.clip((alt - a0) / np.maximum(a1 - a0, 1e-6), 0, 1)
        dist = d[kk - 1] * (1 - f) + d[kk] * f
        dist = np.where(k == 0, d[0], dist)
        enc = np.clip(dist / (MAX_KM * 1000.0) * 65535, 0, 65535).astype(np.int64)
        # the ground's normal there, from the heights 30 m around
        hx, hy = np.sin(az[c]) * dist, np.cos(az[c]) * dist
        e = 30.0
        gx = (dem.at(*frame.lonlat(hx + e, hy)) - dem.at(*frame.lonlat(hx - e, hy))) / (2 * e)
        gy = (dem.at(*frame.lonlat(hx, hy + e)) - dem.at(*frame.lonlat(hx, hy - e))) / (2 * e)
        nz = 1 / np.sqrt(1 + gx * gx + gy * gy)
        out[:, c, 0] = np.where(hit, enc >> 8, 0)
        out[:, c, 1] = np.where(hit, enc & 255, 0)
        out[:, c, 2] = np.where(hit, np.clip((nz - 0.5) * 2 * 255, 0, 255), 0).astype(np.uint8)
        # the skyline softened over a texel: how far the altitude is under the ground's top along this column
        cover = np.clip((top[-1] - alt) / ((ALT_TOP - ALT_BOTTOM) / LAND_H) + 0.5, 0, 1)
        out[:, c, 3] = (cover * 255).astype(np.uint8)
    return out


def seen(dem: Dem, frame: Frame, eye_z: float, pts: np.ndarray) -> np.ndarray:
    """Whether the straight line from the eye to each point (x, y, z from the eye) clears the ground."""
    n = 64
    t = np.linspace(0.04, 0.97, n)[None, :]
    x, y, z = pts[:, 0:1] * t, pts[:, 1:2] * t, pts[:, 2:3] * t
    d = np.hypot(x, y)
    g = dem.at(*frame.lonlat(x, y)) - eye_z - drop(d)
    return np.all(g < z - 2.0, axis=1)


# --- the town --------------------------------------------------------------------------------------------------

def overpass(query: str, cache: Path) -> dict:
    body = urllib.parse.urlencode({'data': query}).encode()
    return json.loads(fetch(OVERPASS, cache, body))


def along(geom: list[dict], step: float, frame: Frame, rng: np.random.Generator) -> list[tuple[float, float]]:
    """Points every `step` metres along a way (a random start, so neighbouring ways don't line up)."""
    x, y = frame.xy([g['lon'] for g in geom], [g['lat'] for g in geom])
    pts, carry = [], rng.uniform(0, step)
    for i in range(len(x) - 1):
        seg = math.hypot(x[i + 1] - x[i], y[i + 1] - y[i])
        s = carry
        while s < seg:
            f = s / seg
            pts.append((x[i] + (x[i + 1] - x[i]) * f, y[i] + (y[i + 1] - y[i]) * f))
            s += step
        carry = s - seg
    return pts


def town(cache: Path, frame: Frame) -> tuple[list, list]:
    s, w, n, e = OSM_BOX
    bbox = f'({s},{w},{n},{e})'
    roads = overpass('[out:json][timeout:120];(way["highway"~"^(motorway|trunk|primary|secondary|tertiary|'
                     'residential|unclassified|motorway_link|trunk_link|primary_link|service)$"]' + bbox
                     + ';node["highway"="street_lamp"]' + bbox + ';);out geom;', cache)
    places = overpass('[out:json][timeout:120];(way["building"]' + bbox + ';way["leisure"="pitch"]' + bbox
                      + ';way["landuse"~"^(retail|commercial|industrial)$"]' + bbox + ';);out center tags;', cache)
    rng = np.random.default_rng(1958)
    lamps: list[tuple[float, float, int]] = []
    mains: list[list[tuple[float, float]]] = []
    for el in roads['elements']:
        if el['type'] == 'node':
            x, y = frame.xy(el['lon'], el['lat'])
            lamps.append((float(x), float(y), 1))
            continue
        kind = el.get('tags', {}).get('highway', '')
        geom = el.get('geometry', [])
        if len(geom) < 2:
            continue
        if kind in ('motorway', 'trunk', 'primary'):
            x, y = frame.xy([g['lon'] for g in geom], [g['lat'] for g in geom])
            mains.append(list(zip(x.tolist(), y.tolist())))
        step = SPACING.get(kind)
        if step is None:
            continue
        for p in along(geom, step, frame, rng):
            # a service road is a driveway or an alley as often as a lit lot
            if kind == 'service' and rng.random() < 0.6:
                continue
            lamps.append((p[0], p[1], 0))
    for el in places['elements']:
        c = el.get('center')
        if not c:
            continue
        x, y = (float(v) for v in frame.xy(c['lon'], c['lat']))
        tags = el.get('tags', {})
        if 'building' in tags:
            if rng.random() < 0.55:
                lamps.append((x, y, 2))
        elif tags.get('leisure') == 'pitch':
            # four floodlight masts round a pitch, on one pitch in four (most are dark at night)
            if rng.random() < 0.25:
                for a in range(4):
                    lamps.append((x + 45 * math.cos(a * 1.571 + 0.6), y + 45 * math.sin(a * 1.571 + 0.6), 3))
        else:
            for _ in range(6):
                lamps.append((x + rng.normal(0, 60), y + rng.normal(0, 60), 4))
    return lamps, mains


def lift(dem: Dem, frame: Frame, eye_z: float, xy: np.ndarray, above: np.ndarray | float) -> np.ndarray:
    d = np.hypot(xy[:, 0], xy[:, 1])
    return dem.at(*frame.lonlat(xy[:, 0], xy[:, 1])) - eye_z - drop(d) + above


def in_view(x: np.ndarray, y: np.ndarray, margin: float = 6.0) -> np.ndarray:
    az = np.degrees(np.arctan2(x, y))
    off = (az - AZ0 + 180) % 360 - 180
    return (np.abs(off) < AZ_HALF + margin) & (np.hypot(x, y) < REACH_M)


def lamps_json(dem: Dem, frame: Frame, eye_z: float, lamps: list) -> tuple[list, list]:
    a = np.array(lamps, np.float64)
    ground = dem.at(*frame.lonlat(a[:, 0], a[:, 1]))
    # the town's lights, not the ski area's up on the Peaks (closed at night)
    keep = in_view(a[:, 0], a[:, 1]) & (ground < TOWN_TOP_M)
    a = a[keep]
    height = np.choose(a[:, 2].astype(int), [8.0, 8.0, 3.5, 20.0, 9.0])
    z = lift(dem, frame, eye_z, a[:, :2], height)
    pts = np.column_stack([a[:, 0], a[:, 1], z])
    vis = seen(dem, frame, eye_z, pts)
    gx = np.floor(a[:, 0] / GROUP_M).astype(int)
    gy = np.floor(a[:, 1] / GROUP_M).astype(int)
    keys = sorted(set(zip(gx.tolist(), gy.tolist())), key=lambda k: -math.hypot(k[0] + 0.5, k[1] + 0.5))
    index = {k: i for i, k in enumerate(keys)}
    gid = np.array([index[k] for k in zip(gx.tolist(), gy.tolist())])
    groups = []
    for i in range(len(keys)):
        m = gid == i
        groups.append([round(float(pts[m, 0].mean()), 1), round(float(pts[m, 1].mean()), 1),
                       round(float(pts[m, 2].mean()), 1), int(m.sum())])
    out = [[round(float(p[0]), 1), round(float(p[1]), 1), round(float(p[2]), 1), int(k), int(g), int(v)]
           for p, k, g, v in zip(pts, a[:, 2], gid, vis)]
    return out, groups


def roads_json(dem: Dem, frame: Frame, eye_z: float, mains: list) -> list:
    out = []
    for line in mains:
        a = np.array(line, np.float64)
        if not in_view(a[:, 0], a[:, 1], 2.0).any():
            continue
        # every 60 m or so is enough for a car's path
        keep = [0]
        for i in range(1, len(a)):
            if math.hypot(*(a[i] - a[keep[-1]])) > 60 or i == len(a) - 1:
                keep.append(i)
        a = a[keep]
        if len(a) < 2:
            continue
        ground = dem.at(*frame.lonlat(a[:, 0], a[:, 1]))
        if (ground > TOWN_TOP_M).any():
            continue
        z = lift(dem, frame, eye_z, a, 1.0)
        vis = seen(dem, frame, eye_z, np.column_stack([a, z + 1.0]))
        out.append([[round(float(p[0]), 1), round(float(p[1]), 1), round(float(q), 1), int(v)]
                    for p, q, v in zip(a, z, vis)])
    return out


# --- the sky ---------------------------------------------------------------------------------------------------

def stars(cache: Path) -> list:
    text = gzip.decompress(fetch(BSC, cache)).decode('latin-1')
    fields = next(ln for ln in text.splitlines() if ln.startswith('line[1]')).split('=')[1].split()
    ra, dec, vmag, bv = (fields.index(k) for k in ('ra', 'dec', 'vmag', 'bv_color'))
    out = []
    body = text.split('<DATA>')[1].split('<END>')[0]
    for ln in body.strip().splitlines():
        f = ln.split('|')
        try:
            r, d, v = float(f[ra]), float(f[dec]), float(f[vmag])
        except ValueError:
            continue
        b = float(f[bv]) if f[bv].strip() else 0.6
        if d >= DEC_MIN and v <= 6.5:
            out.append([round(r, 4), round(d, 4), round(v, 2), round(b, 2)])
    out.sort(key=lambda s: s[2])
    return out


def exr_half_rgb(data: bytes) -> np.ndarray:
    """A scanline OpenEXR of half-float B, G, R channels, ZIP-compressed (16 lines a block), as RGB floats."""
    i = 8
    attrs = {}
    while data[i] != 0:
        j = data.index(b'\0', i)
        name = data[i:j].decode()
        k = data.index(b'\0', j + 1)
        size = struct.unpack_from('<i', data, k + 1)[0]
        attrs[name] = data[k + 5:k + 5 + size]
        i = k + 5 + size
    i += 1
    if attrs['compression'] != b'\x03':
        raise ValueError('only ZIP compression is read')
    x0, y0, x1, y1 = struct.unpack('<4i', attrs['dataWindow'])
    w, h = x1 - x0 + 1, y1 - y0 + 1
    blocks = (h + 15) // 16
    offsets = struct.unpack_from(f'<{blocks}Q', data, i)
    img = np.zeros((h, w, 3), np.float32)
    for off in offsets:
        y, size = struct.unpack_from('<ii', data, off)
        raw = np.frombuffer(zlib.decompress(data[off + 8:off + 8 + size]), np.uint8)
        # undo the predictor, then the split of even and odd bytes
        t =(np.cumsum(np.concatenate([[raw[0]], raw[1:].astype(np.int64) - 128])) % 256).astype(np.uint8)
        half = (len(t) + 1) // 2
        inter = np.empty_like(t)
        inter[0::2] = t[:half]
        inter[1::2] = t[half:]
        lines = min(16, h - (y - y0))
        px = inter.view('<f2').reshape(lines, 3, w).astype(np.float32)  # B, G, R a line
        img[y - y0:y - y0 + lines] = px[:, ::-1, :].transpose(0, 2, 1)
    return img


def soften(img: np.ndarray) -> np.ndarray:
    """The map's faint stars smoothed into the glow the eye sees: each row blurred round the sky over the same
    angle (so many texels near the pole, where a texel is a sliver), then a texel up and down."""
    h, w, _ = img.shape
    dec = 90 - (np.arange(h) + 0.5) / h * (90 - DEC_MIN)
    f = np.fft.fftfreq(w)
    spec = np.fft.fft(img, axis=1)
    sigma = np.clip(1.0 / np.cos(np.radians(dec)), 1.0, w / 4)
    spec *= np.exp(-2 * (np.pi * f[None, :] * sigma[:, None]) ** 2)[..., None]
    img = np.real(np.fft.ifft(spec, axis=1))
    k = np.array([0.25, 0.5, 0.25])
    pad = np.concatenate([img[:1], img, img[-1:]], axis=0)
    return np.maximum(k[0] * pad[:-2] + k[1] * pad[1:-1] + k[2] * pad[2:], 0)


def sky(cache: Path) -> np.ndarray:
    img = exr_half_rgb(fetch(MW, cache))
    h, w, _ = img.shape
    # the map is centred on RA 0h with RA increasing to the left: turn it to RA 0 at the left, increasing right
    img = img[:, ::-1, :]
    img = np.roll(img, -w // 2, axis=1)
    rows = round((90 - DEC_MIN) / 180 * h)
    img = img[:rows]
    # box-averaged down to SKY_W x SKY_H, channel by channel
    img = np.stack([np.asarray(Image.fromarray(img[..., c], 'F').resize((SKY_W, SKY_H), Image.Resampling.BOX))
                    for c in range(3)], axis=-1)
    img = soften(img)
    enc = (np.log10(np.maximum(img, 10 ** LOG_LO)) - LOG_LO) / (LOG_HI - LOG_LO)
    return (np.clip(enc, 0, 1) * 255 + 0.5).astype(np.uint8)


def sidereal_hours(lon: float) -> float:
    """The local sidereal time at NIGHT_UTC (Meeus, Astronomical Algorithms, eq. 12.4)."""
    y, mo, d, hh, mm = NIGHT_UTC
    if mo <= 2:
        y, mo = y - 1, mo + 12
    a = y // 100
    b = 2 - a + a // 4
    jd = int(365.25 * (y + 4716)) + int(30.6001 * (mo + 1)) + d + b - 1524.5 + (hh + mm / 60) / 24
    t = (jd - 2451545.0) / 36525
    gmst = 280.46061837 + 360.98564736629 * (jd - 2451545.0) + 0.000387933 * t * t - t ** 3 / 38710000
    return ((gmst + lon) % 360) / 15


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument('--cache', default=str(ROOT / 'toys' / 'build' / 'skyglow-cache'))
    ap.add_argument('--skip-sky', action='store_true', help='keep sky.png as it is')
    args = ap.parse_args()
    cache = Path(args.cache)
    cache.mkdir(parents=True, exist_ok=True)
    OUT.mkdir(parents=True, exist_ok=True)

    dem = Dem(cache)
    lon, lat, eye_z = the_eye(dem)
    frame = Frame(lon, lat)
    Image.fromarray(land(dem, frame, eye_z), 'RGBA').save(OUT / 'land.png', optimize=True)
    lamps, mains = town(cache, frame)
    lamp_rows, groups = lamps_json(dem, frame, eye_z, lamps)
    roads = roads_json(dem, frame, eye_z, mains)
    if not args.skip_sky:
        Image.fromarray(sky(cache), 'RGB').save(OUT / 'sky.png', optimize=True)
    doc = {
        'view': {'lon': round(lon, 5), 'lat': round(lat, 5), 'eye_m': round(eye_z, 1), 'az0': AZ0,
                 'az_half': AZ_HALF, 'alt_top': ALT_TOP, 'alt_bottom': ALT_BOTTOM, 'max_km': MAX_KM},
        'sky': {'lst_hours': round(sidereal_hours(lon), 4), 'lat': round(lat, 5), 'dec_min': DEC_MIN,
                'log_lo': LOG_LO, 'log_hi': LOG_HI},
        'stars': stars(cache),
        'lamps': lamp_rows,
        'groups': groups,
        'roads': roads,
    }
    (OUT / 'skyglow.json').write_text(json.dumps(doc, separators=(',', ':')) + '\n')
    kinds = np.bincount([r[3] for r in lamp_rows], minlength=5)
    print(f'eye {lon:.5f} {lat:.5f} {eye_z:.0f} m; {len(lamp_rows)} lamps {kinds.tolist()}, '
          f'{sum(r[5] for r in lamp_rows)} seen, {len(groups)} groups, {len(roads)} roads, '
          f'{len(doc["stars"])} stars, LST {doc["sky"]["lst_hours"]:.2f} h')


if __name__ == '__main__':
    main()
