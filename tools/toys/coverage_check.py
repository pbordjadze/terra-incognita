#!/usr/bin/env python3
"""No region of Terra's globe is left empty: fails when the lights of the toys Terra's doors open
(toys/terra/src/doors/*.rs) leave a region with none, or leave land or sea farther from its nearest
light than the ceiling in ci/ceilings/coverage.json. The ceiling may only come down (`--tighten` lowers it
to what the map measures now), so a gap filled stays filled and a toy taken off can't quietly reopen one.
Run by ci/lint.sh.

    python3 tools/toys/coverage_check.py            # check
    python3 tools/toys/coverage_check.py --report   # every region's lights, and the worst gaps
    python3 tools/toys/coverage_check.py --tighten  # lower the ceiling to now
    python3 tools/toys/coverage_check.py --build    # remake the grid from Globe/ (needs Pillow)
    python3 tools/toys/coverage_check.py --map out.png [--add lon,lat ...]  # a picture (needs Pillow)

The regions are the UN subregions of Globe/globe.json's countries ("Seven seas (open ocean)" holds the
far islands), and the gaps are measured on a 256 x 128 grid of the Earth in
tools/toys/coverage_grid.txt: one row a line, `.` sea, a letter the subregion of the country there
(the order in its header line). Made from Globe/geo.png and Globe/ids.png by `--build`.
"""
import json
import math
import re
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
TOYS = ROOT / 'toys'
GRID = ROOT / 'tools' / 'toys' / 'coverage_grid.txt'
CEILING = ROOT / 'ci' / 'ceilings' / 'coverage.json'
EARTH_KM = 6371.0
# Measured within these latitudes: the poles' last degrees are a few grid cells stretched around a point.
LAND_LAT, SEA_LAT = 80.0, 70.0
LETTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz'


def held_crates() -> dict[str, Path]:
    """Each crate Terra links, by name, and its directory."""
    cargo = (TOYS / 'terra' / 'Cargo.toml').read_text()
    found = re.findall(r'^(\w+) = \{ path = "([^"]+)" \}', cargo, re.MULTILINE)
    return {name: (TOYS / 'terra' / path).resolve() for name, path in found}


def crate_place(crate: Path) -> tuple[float, float] | None:
    """A crate's `pub const PLACE: (f64, f64) = (lon, lat);`."""
    for path in sorted((crate / 'src').rglob('*.rs')):
        m = re.search(r'pub const PLACE: \(f64, f64\) = \(\s*(-?[\d.]+),\s*(-?[\d.]+)\s*\)', path.read_text())
        if m:
            return float(m[1]), float(m[2])
    return None


def lights() -> dict[str, tuple[float, float]]:
    """Each door's id and where its light sits (lon, lat)."""
    places = ''.join(p.read_text() for p in sorted((TOYS / 'terra' / 'src' / 'doors').glob('*.rs')))
    crates = held_crates()
    out: dict[str, tuple[float, float]] = {}
    for door in re.split(r'\bDoor\s*\{', places)[1:]:
        ident = re.search(r'id:\s*"(\w+)"', door)
        at = re.search(r'at:\s*\[([^\]]+)\]', door)
        if not ident or not at:
            continue
        literal = re.fullmatch(r'\s*(-?[\d.]+),\s*(-?[\d.]+),?\s*', at[1])
        if literal:
            out[ident[1]] = (float(literal[1]), float(literal[2]))
            continue
        named = re.match(r'\s*(\w+)::PLACE\.0', at[1])
        crate = crates.get(named[1]) if named else None
        place = crate_place(crate) if crate else None
        if place is None:
            raise SystemExit(f'coverage: cannot find where door {ident[1]!r} sits ({at[1].strip()})')
        out[ident[1]] = place
    if not out:
        raise SystemExit('coverage: no doors found in toys/terra/src/doors/*.rs (has its shape changed?)')
    return out


def read_grid() -> tuple[list[str], np.ndarray]:
    """The regions' names and the grid: -1 sea, else the region's index."""
    lines = GRID.read_text().splitlines()
    names = json.loads(lines[0])
    rows = [ln for ln in lines[1:] if ln and not ln.startswith('#')]
    grid = np.array([[-1 if ch == '.' else LETTERS.index(ch) for ch in row] for row in rows], dtype=int)
    return names, grid


def axes(grid: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    h, w = grid.shape
    lat = 90 - (np.arange(h) + 0.5) * 180 / h
    lon = -180 + (np.arange(w) + 0.5) * 360 / w
    return np.meshgrid(np.radians(lon), np.radians(lat))


def distance_km(grid: np.ndarray, points: list[tuple[float, float]]) -> np.ndarray:
    """Each cell's great-circle distance to its nearest light."""
    lon, lat = axes(grid)
    best = np.full(grid.shape, math.pi)
    for plon, plat in points:
        a, b = math.radians(plon), math.radians(plat)
        c = np.sin(lat) * math.sin(b) + np.cos(lat) * math.cos(b) * np.cos(lon - a)
        best = np.minimum(best, np.arccos(np.clip(c, -1, 1)))
    return best * EARTH_KM


def region_of(names: list[str], grid: np.ndarray, lon: float, lat: float) -> str:
    """The region a light sits in: its cell's, or the nearest land cell's within ~600 km (a coast, a reef)."""
    h, w = grid.shape
    x, y = int((lon + 180) / 360 * w) % w, min(h - 1, max(0, int((90 - lat) / 180 * h)))
    for r in range(5):
        for dy in range(-r, r + 1):
            for dx in range(-r, r + 1):
                v = grid[min(h - 1, max(0, y + dy)), (x + dx) % w]
                if v >= 0:
                    return names[v]
    return 'Seven seas (open ocean)'


def measure(extra: list[tuple[float, float]] | None = None) -> dict:
    names, grid = read_grid()
    doors = lights()
    points = list(doors.values()) + (extra or [])
    dist = distance_km(grid, points)
    _, lat = axes(grid)
    land = (grid >= 0) & (np.abs(np.degrees(lat)) <= LAND_LAT)
    sea = (grid < 0) & (np.abs(np.degrees(lat)) <= SEA_LAT)
    held: dict[str, list[str]] = {n: [] for n in names}
    for ident, (lon, la) in doors.items():
        held.setdefault(region_of(names, grid, lon, la), []).append(ident)
    for i, (lon, la) in enumerate(extra or []):
        held.setdefault(region_of(names, grid, lon, la), []).append(f'+{i}')
    return {
        'names': names, 'grid': grid, 'dist': dist, 'held': held,
        'land_km': math.ceil(float(dist[land].max())), 'sea_km': math.ceil(float(dist[sea].max())),
        'empty': sorted(n for n, ids in held.items() if not ids),
    }


def worst(m: dict, mask: np.ndarray, n: int = 8) -> list[tuple[int, float, float]]:
    """The n worst gaps, each at least 1,500 km from the last."""
    lon, lat = axes(m['grid'])
    d = np.where(mask, m['dist'], 0.0)
    out = []
    for _ in range(n):
        y, x = np.unravel_index(int(d.argmax()), d.shape)
        if d[y, x] <= 0:
            break
        out.append((int(d[y, x]), round(math.degrees(lon[y, x]), 1), round(math.degrees(lat[y, x]), 1)))
        c = np.sin(lat) * math.sin(lat[y, x]) + np.cos(lat) * math.cos(lat[y, x]) * np.cos(lon - lon[y, x])
        d[np.arccos(np.clip(c, -1, 1)) * EARTH_KM < 1500] = 0
    return out


def build() -> None:
    from PIL import Image  # only to remake the grid; the check itself needs numpy alone

    countries = json.loads((ROOT / 'Globe' / 'globe.json').read_text())['countries']
    names = sorted({c['sub'] for c in countries})
    geo = np.asarray(Image.open(ROOT / 'Globe' / 'geo.png').convert('RGBA'))
    ids = np.asarray(Image.open(ROOT / 'Globe' / 'ids.png').convert('L')).astype(int)
    h, w = 128, 256
    sy, sx = geo.shape[0] // h, geo.shape[1] // w
    lines = [json.dumps(names)]
    for y in range(h):
        row = []
        for x in range(w):
            block = (slice(y * sy, (y + 1) * sy), slice(x * sx, (x + 1) * sx))
            if not (geo[block][..., 0] > 128).any():
                row.append('.')
                continue
            vals = ids[block][ids[block] > 0]
            if vals.size == 0:
                row.append('.')
                continue
            country = countries[int(np.bincount(vals).argmax()) - 1]
            row.append(LETTERS[names.index(country['sub'])])
        lines.append(''.join(row))
    GRID.write_text('\n'.join(lines) + '\n')
    print(f'wrote {GRID.relative_to(ROOT)}')


def picture(out: str, extra: list[tuple[float, float]]) -> None:
    from PIL import Image, ImageDraw

    m = measure(extra)
    grid, dist = m['grid'], m['dist']
    scale = 4
    h, w = grid.shape
    land = grid >= 0
    t = np.clip(dist / 3000.0, 0, 1)
    rgb = np.zeros((h, w, 3))
    rgb[land] = np.stack([0.25 + 0.7 * t, 0.62 - 0.4 * t, 0.35 - 0.2 * t], -1)[land]
    ts = np.clip((dist - 2500.0) / 2500.0, 0, 1)  # the sea reddens only far from every light
    rgb[~land] = np.stack([0.08 + 0.5 * ts, 0.12 + 0 * ts, 0.26 - 0.12 * ts], -1)[~land]
    img = Image.fromarray((rgb * 255).astype(np.uint8)).resize((w * scale, h * scale), Image.Resampling.NEAREST)
    draw = ImageDraw.Draw(img)
    doors = lights()
    for (lon, lat), new in [(p, False) for p in doors.values()] + [(p, True) for p in extra]:
        x, y = (lon + 180) / 360 * w * scale, (90 - lat) / 180 * h * scale
        draw.ellipse([x - 5, y - 5, x + 5, y + 5], fill=(255, 220, 90) if not new else (255, 90, 200),
                     outline=(0, 0, 0))
    img.save(out)
    print(f'wrote {out}: land gap {m["land_km"]} km, sea gap {m["sea_km"]} km, empty {m["empty"]}')


def main(argv: list[str]) -> int:
    if '--build' in argv:
        build()
        return 0
    extra = [tuple(float(v) for v in a.split(',')) for a in argv[argv.index('--add') + 1:]] if '--add' in argv else []
    if '--map' in argv:
        picture(argv[argv.index('--map') + 1], extra)  # type: ignore[arg-type]
        return 0
    m = measure()
    if '--report' in argv:
        for name in m['names']:
            print(f'{name:28} {", ".join(m["held"].get(name, [])) or "-- empty --"}')
        _, lat = axes(m['grid'])
        print(f'land: farthest {m["land_km"]} km', worst(m, (m['grid'] >= 0) & (np.abs(np.degrees(lat)) <= LAND_LAT)))
        print(f'sea: farthest {m["sea_km"]} km', worst(m, (m['grid'] < 0) & (np.abs(np.degrees(lat)) <= SEA_LAT)))
        return 0
    if '--tighten' in argv:
        CEILING.write_text(json.dumps({'land_km': m['land_km'], 'sea_km': m['sea_km'], 'empty': m['empty']},
                                      indent=2) + '\n')
        print(f'ceiling now: land {m["land_km"]} km, sea {m["sea_km"]} km, empty {m["empty"]}')
        return 0
    ceiling = json.loads(CEILING.read_text())
    problems = []
    for name in m['empty']:
        if name not in ceiling['empty']:
            problems.append(f'{name}: no toy on Terra\'s globe sits in it any more')
    for kind in ('land_km', 'sea_km'):
        if m[kind] > ceiling[kind]:
            problems.append(f'{kind}: somewhere is {m[kind]} km from its nearest light, past the ceiling of '
                            f'{ceiling[kind]} km (`--report` shows where)')
    if m['land_km'] < ceiling['land_km'] - 50 or m['sea_km'] < ceiling['sea_km'] - 50 or \
            set(m['empty']) < set(ceiling['empty']):
        print('coverage: better than its ceiling; `python3 tools/toys/coverage_check.py --tighten` to keep it')
    for p in problems:
        print(f'coverage: {p}', file=sys.stderr)
    return 1 if problems else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
