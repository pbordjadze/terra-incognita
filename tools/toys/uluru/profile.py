#!/usr/bin/env python3
"""Uluṟu's outline as seen from the sunset viewing area, traced from elevation data, for `toys/uluru`'s
`rock::profile` and its gullies (`rock::GULLY_AT`).

Reads Mapzen/AWS Terrain Tiles (terrarium PNGs, zoom 14, SRTM-derived; https://registry.opendata.aws/terrain-tiles/),
casts a ray for each bearing across the rock from the viewing point, and prints, for 64 steps from the
rock's left end to its right: the skyline's height and the foot's (both as a fraction of the skyline's
greatest), and the re-entrants of the face (where the first rock along a ray lies furthest back: the
gullies), with how deep each is.

    mkdir -p /tmp/dem && python3 tools/toys/uluru/profile.py /tmp/dem     # downloads the nine tiles once
"""

import math
import sys
import urllib.request
from pathlib import Path

import numpy as np
from PIL import Image

Z = 14
TILES = [(x, y) for y in (9384, 9385, 9386) for x in (14154, 14155, 14156)]
EYE = (
    131.0128,
    -25.3368,
)  # the toy's PLACE: the sunset viewing area, our reading of the park map
STEPS = 96


def mosaic(cache: Path) -> np.ndarray:
    rows = []
    for y in (9384, 9385, 9386):
        row = []
        for x in (14154, 14155, 14156):
            f = cache / f"t_{x}_{y}.png"
            if not f.exists():
                urllib.request.urlretrieve(
                    f"https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{Z}/{x}/{y}.png",
                    f,
                )
            a = np.asarray(Image.open(f).convert("RGB"), dtype=np.float64)
            row.append(a[..., 0] * 256 + a[..., 1] + a[..., 2] / 256 - 32768)
        rows.append(np.hstack(row))
    return np.vstack(rows)


def component(mask: np.ndarray, seed: tuple) -> np.ndarray:
    """The connected part of `mask` that holds `seed` (the rock, not the dunes)."""
    out = np.zeros_like(mask)
    todo = [seed]
    while todo:
        y, x = todo.pop()
        if (
            0 <= y < mask.shape[0]
            and 0 <= x < mask.shape[1]
            and mask[y, x]
            and not out[y, x]
        ):
            out[y, x] = True
            todo += [(y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)]
    return out


def pixel(lon: float, lat: float) -> tuple[float, float]:
    n = 2**Z * 256
    x = (lon + 180) / 360 * n - 14154 * 256
    y = (1 - math.asinh(math.tan(math.radians(lat))) / math.pi) / 2 * n - 9384 * 256
    return x, y


def main() -> None:
    cache = Path(sys.argv[1] if len(sys.argv) > 1 else "/tmp/dem")
    cache.mkdir(parents=True, exist_ok=True)
    dem = mosaic(cache)
    plain = float(np.percentile(dem, 30))
    metres = 40075016.686 * math.cos(math.radians(EYE[1])) / (2**Z * 256)
    ex, ey = pixel(*EYE)
    eye_h = dem[int(ey), int(ex)] + 1.7

    def sample(px: float, py: float) -> float:
        return float(dem[round(py), round(px)])

    rock = component(dem > plain + 25, np.unravel_index(int(dem.argmax()), dem.shape))
    ys, xs = np.nonzero(rock)
    bearings = np.arctan2(xs - ex, ey - ys)  # 0 north, clockwise
    lo, hi = bearings.min(), bearings.max()
    sky, foot, back = [], [], []
    for i in range(STEPS + 1):
        b = lo + (hi - lo) * i / STEPS
        best, first, first_d = -9.0, None, None
        for d in np.arange(5.0, 1000.0, 0.25):
            px, py = ex + math.sin(b) * d, ey - math.cos(b) * d
            if not (0 <= px < dem.shape[1] - 1 and 0 <= py < dem.shape[0] - 1):
                break
            h = sample(px, py)
            ang = math.atan2(h - eye_h, d * metres)
            on = rock[round(py), round(px)]
            if first is None and rock[round(py), round(px)]:
                first, first_d = ang, d
            if on:
                best = max(best, ang)
        sky.append(best)
        base_ang = (
            math.atan2(plain - eye_h, (first_d or 1) * metres) if first_d else best
        )
        foot.append(base_ang)
        back.append(first_d * metres if first_d else float("nan"))
    sky, foot = np.array(sky), np.array(foot)
    top = sky.max() - foot.min()
    print("# x  skyline  foot  distance-to-face(m)")
    for i in range(STEPS + 1):
        print(
            f"{i / STEPS:.3f} {(sky[i] - foot.min()) / top:.3f} {(foot[i] - foot.min()) / top:.3f} {back[i]:.0f}"
        )
    print(
        f"# width {math.degrees(hi - lo):.2f} deg, height {math.degrees(top):.2f} deg"
    )


if __name__ == "__main__":
    main()
