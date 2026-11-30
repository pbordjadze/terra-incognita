#!/usr/bin/env python3
"""The Scramble's data: Shibuya Crossing, Tokyo, from OpenStreetMap, in metres round the crossing.

    python3 tools/toys/scramble/build.py [--cache <dir>]

Writes toys/scramble/data/shibuya.json. Never hand-edit it; rebuild.

Fetched through the Overpass API (OpenStreetMap contributors, ODbL): the crossing's five signalled
crosswalks tagged crossing:scramble=yes (the four sides and the one marked diagonal, south-east to
north-west), the buildings within BUILDINGS_M with their height (height, else levels x 3.5 m, else 10 m),
and the streets near the crossing with their lanes (their kerbs are drawn from the centre line and the
lanes, see below).

shibuya.json, metres east (x) and north (y) of ORIGIN:
  crosswalks  [{id, a, b, marked, ca, cb}]: the ends, and the corner (index into corners) at each end. The
              four sides and the marked diagonal are OpenStreetMap's; the unmarked diagonal (north-east
              to south-west), which people walk though nothing is painted there, joins the two corners'
              middles.
  corners     [{id, at, arms}]: the middle of a corner's crosswalk ends, and the sidewalks people come
              in by and leave along, each two points (near, far). The arms are drawn: placed by hand along
              the sidewalks on OpenStreetMap's footways map (ARMS), not measured.
  buildings   [{h, pts, name}]: footprints (anticlockwise) and heights, MAGNET left out: the camera
              stands on its roof.
  kerbs       [[x, y], ...]: the streets' edges near the crossing, drawn from each street's centre
              line offset by half its width (LANE_M a lane; a guess), broken where it enters the
              crossing or a building.
  lanes       [{a, b}]: the cars' ways through the crossing (drawn, along the streets' centre lines).
  camera      [x, y, z]: the eye, on MAGNET's roof (its height from OpenStreetMap, plus a standing eye).
"""
import argparse
import itertools
import json
import math
import urllib.parse
import urllib.request
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / 'toys' / 'scramble' / 'data' / 'shibuya.json'
ORIGIN = (139.7005, 35.6595)
MIRRORS = ['https://overpass-api.de/api/interpreter', 'https://overpass.kumi.systems/api/interpreter',
           'https://maps.mail.ru/osm/tools/overpass/api/interpreter']
BUILDINGS_M = 230
QUERY = ('[out:json][timeout:90];('
         f'way(around:80,{ORIGIN[1]},{ORIGIN[0]})["footway"="crossing"]["crossing:scramble"="yes"];'
         f'way(around:{BUILDINGS_M},{ORIGIN[1]},{ORIGIN[0]})["building"];'
         f'way(around:170,{ORIGIN[1]},{ORIGIN[0]})["highway"~"^(primary|secondary|tertiary|tertiary_link|unclassified)$"];'
         ');out geom tags;')
LANE_M = 3.1
# the sidewalks people come in by (near the corner, then far along the street), placed by hand on the
# footways of OpenStreetMap's map round the crossing: drawn, not measured
ARMS = {
    'nw': [[[-32, 15], [-85, 17]], [[-22, 28], [-55, 60]], [[4, 28], [12, 80]]],
    'ne': [[[25, 25], [33, 80]], [[33, 9], [90, 7]]],
    'se': [[[33, -13], [90, -11]], [[17, -30], [28, -75]]],
    'sw': [[[-30, -14], [-85, -14]], [[-14, -30], [-16, -80]]],
}
EYE_M = 1.6


def xy(lon: float, lat: float) -> list[float]:
    k = math.cos(math.radians(ORIGIN[1]))
    return [round((lon - ORIGIN[0]) * 111320.0 * k, 2), round((lat - ORIGIN[1]) * 110574.0, 2)]


def fetch(cache: Path) -> dict:
    name = cache / 'shibuya-overpass.json'
    if name.exists():
        return json.loads(name.read_text())
    body = urllib.parse.urlencode({'data': QUERY}).encode()
    last = None
    for url in MIRRORS:
        try:
            req = urllib.request.Request(url, data=body, headers={'User-Agent': 'terra-incognita data build'})
            with urllib.request.urlopen(req, timeout=150) as r:
                data = json.loads(r.read())
            name.write_text(json.dumps(data))
            return data
        except Exception as e:  # noqa: BLE001 the next mirror may answer
            last = e
    raise SystemExit(f'no Overpass mirror answered: {last}')


def chains(ways: list[list[list[float]]]) -> list[list[list[float]]]:
    """Ways joined end to end where they share an end (the south crosswalk is three ways)."""
    out = [list(w) for w in ways]
    joined = True
    while joined:
        joined = False
        for i in range(len(out)):
            for j in range(len(out)):
                if i == j:
                    continue
                a, b = out[i], out[j]
                if a[-1] == b[0]:
                    out[i] = a + b[1:]
                elif a[-1] == b[-1]:
                    out[i] = a + b[::-1][1:]
                else:
                    continue
                del out[j]
                joined = True
                break
            if joined:
                break
    return out


def name_sides(sides: list, mid: np.ndarray) -> dict:
    """The four side crosswalks by the side of the middle they lie on: n, e, s, w."""
    named = {}
    for a, b in sides:
        m = (a + b) / 2 - mid
        side = ('e' if m[0] > 0 else 'w') if abs(m[0]) > abs(m[1]) else ('n' if m[1] > 0 else 's')
        named[side] = (a, b)
    return named


def ends_of(cid: str, a: np.ndarray, b: np.ndarray) -> tuple[str, str]:
    """Each end's corner, by which side of its crosswalk it is: a side's ends are its two corners."""
    if cid in ('n', 's'):
        lo, hi = (cid + 'w', cid + 'e')
        return (lo, hi) if a[0] < b[0] else (hi, lo)
    if cid in ('w', 'e'):
        lo, hi = ('s' + cid, 'n' + cid)
        return (lo, hi) if a[1] < b[1] else (hi, lo)
    top, bottom = (a, b) if a[1] > b[1] else (b, a)
    pair = ('nw', 'se') if top[0] < bottom[0] else ('ne', 'sw')
    return pair if top is a else (pair[1], pair[0])


def crosswalks(els: list) -> tuple[list, list]:
    ways = [[xy(g['lon'], g['lat']) for g in e['geometry']] for e in els
            if e.get('tags', {}).get('crossing:markings') == 'zebra']
    segs = [(np.array(c[0]), np.array(c[-1])) for c in chains(ways)]
    segs = [s for s in segs if np.linalg.norm(s[1] - s[0]) > 8.0]
    assert len(segs) == 5, f'expected five crosswalks, found {len(segs)}'
    mid = np.mean([p for s in segs for p in s], axis=0)
    # the diagonal passes nearest the middle; the sides by where their middles lie
    segs.sort(key=lambda s: np.linalg.norm((s[0] + s[1]) / 2 - mid))
    diag, sides = segs[0], segs[1:]
    named = name_sides(sides, mid)
    walks = []
    for cid, (a, b) in list(named.items()) + [('d', diag)]:
        walks.append({'id': cid, 'a': a, 'b': b, 'marked': True})
    ids = ['nw', 'ne', 'se', 'sw']
    ends: dict[str, list] = {c: [] for c in ids}
    for w in walks:
        ca, cb = ends_of(w['id'], w['a'], w['b'])
        w['ca'], w['cb'] = ids.index(ca), ids.index(cb)
        ends[ca].append(w['a'])
        ends[cb].append(w['b'])
    corners = [{'id': c, 'at': np.mean(ends[c], axis=0)} for c in ids]
    # the unmarked diagonal joins the two corners the marked one doesn't
    left = [i for i in range(4) if all(i not in (w['ca'], w['cb']) for w in walks if w['id'] == 'd')]
    walks.append({'id': 'x', 'a': corners[left[0]]['at'], 'b': corners[left[1]]['at'], 'marked': False,
                  'ca': left[0], 'cb': left[1]})
    for w in walks:
        assert w['ca'] != w['cb'], w
    return walks, corners


def height(t: dict) -> float:
    try:
        return float(t['height'])
    except (KeyError, ValueError):
        pass
    try:
        return float(t['building:levels']) * 3.5
    except (KeyError, ValueError):
        return 10.0


def area(pts: np.ndarray) -> float:
    x, y = pts[:, 0], pts[:, 1]
    return 0.5 * float(np.dot(x, np.roll(y, -1)) - np.dot(y, np.roll(x, -1)))


def buildings(els: list) -> list:
    out = []
    for e in els:
        t = e.get('tags', {})
        if 'building' not in t or t.get('name') == 'MAGNET SHIBUYA':
            continue
        pts = np.array([xy(g['lon'], g['lat']) for g in e['geometry']])[:-1]
        keep = [pts[0]]
        for p in pts[1:]:
            if np.linalg.norm(p - keep[-1]) > 1.2:
                keep.append(p)
        pts = np.array(keep)
        if len(pts) < 3 or abs(area(pts)) < 40 or np.linalg.norm(pts.mean(0)) > BUILDINGS_M:
            continue
        if area(pts) < 0:
            pts = pts[::-1]
        h = height(t)
        if h < 4:
            continue
        out.append({'h': round(h, 1), 'pts': pts, 'name': t.get('name', '')})
    return out


def inside(p: np.ndarray, poly: np.ndarray) -> bool:
    x, y = p
    n = len(poly)
    hit = False
    for i in range(n):
        (x1, y1), (x2, y2) = poly[i], poly[(i + 1) % n]
        if (y1 > y) != (y2 > y) and x < x1 + (y - y1) * (x2 - x1) / (y2 - y1):
            hit = not hit
    return hit


def kerbs(els: list, junction: np.ndarray, blocks: list) -> list:
    """Each street's two edges, sampled every metre, kept where outside the crossing and every building."""
    out = []
    for e in els:
        t = e.get('tags', {})
        if 'highway' not in t or 'building' in t:
            continue
        lanes = float(t.get('lanes', '2' if t.get('oneway') != 'yes' else '1'))
        half = lanes * LANE_M / 2 + 0.5
        pts = np.array([xy(g['lon'], g['lat']) for g in e['geometry']])
        for side in (-1.0, 1.0):
            run: list = []
            # sampled along each piece, offset to its left or right
            for a, b in itertools.pairwise(pts):
                d = b - a
                n = max(1, int(np.linalg.norm(d)))
                nrm = np.array([-d[1], d[0]]) / (np.linalg.norm(d) + 1e-9)
                for k in range(n):
                    p = a + d * (k / n) + nrm * half * side
                    ok = np.linalg.norm(p) < 120 and not inside(p, junction) and not any(
                        inside(p, bl) for bl in blocks if np.linalg.norm(bl.mean(0) - p) < 60)
                    if ok:
                        run.append([round(float(p[0]), 2), round(float(p[1]), 2)])
                    else:
                        if len(run) > 3:
                            out.append(run)
                        run = []
            if len(run) > 3:
                out.append(run)
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument('--cache', type=Path, default=Path('/tmp/scramble-cache'))
    args = ap.parse_args()
    args.cache.mkdir(parents=True, exist_ok=True)
    els = fetch(args.cache)['elements']
    walks, corners = crosswalks([e for e in els if e.get('tags', {}).get('footway') == 'crossing'])
    blds = buildings(els)
    magnet = next(e for e in els if e.get('tags', {}).get('name') == 'MAGNET SHIBUYA')
    mpts = np.array([xy(g['lon'], g['lat']) for g in magnet['geometry']])[:-1]
    ends = np.array([p for w in walks if w['marked'] for p in (w['a'], w['b'])])
    centre = ends.mean(0)
    order = np.argsort(np.arctan2(ends[:, 1] - centre[1], ends[:, 0] - centre[0]))
    junction = ends[order]
    streets = [e for e in els if 'highway' in e.get('tags', {})]
    kerb = kerbs(streets, junction, [b['pts'] for b in blds] + [mpts])
    # the cars' ways: straight through the middle, west-east (Dogenzaka to the old Oyama road) and north-south
    # (Jingu-dori), kept to the left as Japan drives
    lanes = [{'a': [-90.0, 5.0], 'b': [90.0, -5.0]}, {'a': [19.0, 90.0], 'b': [-3.0, -90.0]}]
    # the corner's sidewalk ends: whichever corner a crosswalk end belongs to
    for c in corners:
        c['arms'] = ARMS[c['id']]
    eye = list(mpts.mean(0)) + [height(magnet['tags']) + EYE_M]

    def r(v):
        if isinstance(v, np.ndarray):
            return [round(float(x), 2) for x in v.ravel()] if v.ndim == 1 else [r(x) for x in v]
        if isinstance(v, list):
            return [r(x) for x in v]
        if isinstance(v, dict):
            return {k: r(x) for k, x in v.items()}
        if isinstance(v, float):
            return round(v, 2)
        return v

    data = {
        '_': 'Shibuya Crossing in metres east and north of the origin; built by tools/toys/scramble/build.py from '
             'OpenStreetMap (ODbL); never hand-edit.',
        'origin': list(ORIGIN),
        'crosswalks': r(walks),
        'corners': r(corners),
        'buildings': r(blds),
        'kerbs': kerb,
        'lanes': lanes,
        'camera': r(np.array(eye)),
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(data, separators=(',', ':'), ensure_ascii=False) + '\n')
    print(f'{OUT}: {len(walks)} crosswalks, {len(blds)} buildings, {len(kerb)} kerbs, '
          f'{OUT.stat().st_size // 1024} KB')


if __name__ == '__main__':
    main()
