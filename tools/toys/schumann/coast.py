#!/usr/bin/env python3
"""Schumann's display list of the Earth (toys/schumann/data/coast.bin): the globe's own coast and land
borders (Globe/geo.png, the same distance fields every globe toy draws) turned into polylines for a vector
beam, and a coarse land map for where the lightning falls.

    python3 tools/toys/schumann/coast.py

A vector monitor draws lines, not pixels, so the coast is traced where geo.png's signed distance crosses
zero (marching squares at 2048 x 1024, interpolated), chained into polylines, thinned by Douglas-Peucker to
about a tenth of a degree, and islands smaller than a few pixels of the drawn globe dropped. The borders come
from the B channel the same way, only where the distance is small (|d| < 4 px), since far from any border
its sign flips without a line there.

Layout, little-endian:
  u32 polylines, then per polyline: u8 kind (0 coast, 1 border), u16 n, n x (i16 lon * 180, i16 lat * 180)
  then the land map: 180 x 90 u8 (each 2 degrees; longitude from -180, latitude down from 90), the share of
  the cell that is land, 0..255
"""

import struct
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / "toys" / "schumann" / "data" / "coast.bin"
STEP = 2  # sample geo.png every STEP pixels: 2048 x 1024
TOL_DEG = 0.16  # Douglas-Peucker tolerance
MIN_EXTENT_DEG = (
    0.9,
    2.0,
)  # a coast / border polyline smaller than this across is dropped


def contour(field: np.ndarray, valid: np.ndarray) -> list[list[tuple[float, float]]]:
    """Segments where `field` crosses 0 (marching squares), chained into polylines, in pixel coordinates."""

    a = field[:-1, :-1]
    b = field[:-1, 1:]
    c = field[1:, 1:]
    d = field[1:, :-1]
    ok = valid[:-1, :-1] & valid[:-1, 1:] & valid[1:, 1:] & valid[1:, :-1]
    code = (a > 0) * 1 + (b > 0) * 2 + (c > 0) * 4 + (d > 0) * 8
    code = np.where(ok, code, 0)
    ys, xs = np.nonzero((code != 0) & (code != 15))

    def edge(y: int, x: int, e: int) -> tuple[float, float]:
        # edges: 0 top (a-b), 1 right (b-c), 2 bottom (d-c), 3 left (a-d)
        va, vb, vc, vd = (
            field[y, x],
            field[y, x + 1],
            field[y + 1, x + 1],
            field[y + 1, x],
        )
        if e == 0:
            t = va / (va - vb)
            return (x + t, float(y))
        if e == 1:
            t = vb / (vb - vc)
            return (x + 1.0, y + t)
        if e == 2:
            t = vd / (vd - vc)
            return (x + t, y + 1.0)
        t = va / (va - vd)
        return (float(x), y + t)

    table = {
        1: [(3, 0)],
        2: [(0, 1)],
        3: [(3, 1)],
        4: [(1, 2)],
        5: [(3, 0), (1, 2)],
        6: [(0, 2)],
        7: [(3, 2)],
        8: [(2, 3)],
        9: [(2, 0)],
        10: [(0, 1), (2, 3)],
        11: [(2, 1)],
        12: [(1, 3)],
        13: [(1, 0)],
        14: [(0, 3)],
    }

    # each segment's ends keyed by the shared edge, so neighbours chain exactly
    def key(y: int, x: int, e: int) -> tuple[int, int, int]:
        if e == 0:
            return (y, x, 0)
        if e == 2:
            return (y + 1, x, 0)
        if e == 3:
            return (y, x, 1)
        return (y, x + 1, 1)

    nxt: dict = {}
    pos: dict = {}
    for y, x in zip(ys.tolist(), xs.tolist()):
        for e0, e1 in table[int(code[y, x])]:
            k0, k1 = key(y, x, e0), key(y, x, e1)
            pos[k0] = edge(y, x, e0)
            pos[k1] = edge(y, x, e1)
            nxt.setdefault(k0, []).append(k1)
            nxt.setdefault(k1, []).append(k0)
    seen: set = set()
    lines = []
    # start at the ends first (degree 1), then the loops
    starts = [k for k, v in nxt.items() if len(v) == 1] + list(nxt.keys())
    for s in starts:
        if s in seen:
            continue
        line = [s]
        seen.add(s)
        cur = s
        while True:
            options = [n for n in nxt[cur] if n not in seen]
            if not options:
                # close a loop
                if len(line) > 2 and s in nxt[cur]:
                    line.append(s)
                break
            cur = options[0]
            seen.add(cur)
            line.append(cur)
        if len(line) >= 2:
            lines.append([pos[k] for k in line])
    return lines


def simplify(pts: np.ndarray, tol: float) -> np.ndarray:
    """Douglas-Peucker, iterative."""
    keep = np.zeros(len(pts), bool)
    keep[0] = keep[-1] = True
    stack = [(0, len(pts) - 1)]
    while stack:
        i, j = stack.pop()
        if j <= i + 1:
            continue
        a, b = pts[i], pts[j]
        ab = b - a
        n = np.hypot(*ab)
        seg = pts[i + 1 : j] - a
        if n < 1e-9:
            dist = np.hypot(seg[:, 0], seg[:, 1])
        else:
            dist = np.abs(seg[:, 0] * ab[1] - seg[:, 1] * ab[0]) / n
        k = int(np.argmax(dist))
        if dist[k] > tol:
            m = i + 1 + k
            keep[m] = True
            stack += [(i, m), (m, j)]
    return pts[keep]


def to_deg(line: list[tuple[float, float]], w: int, h: int) -> np.ndarray:
    p = np.array(line, dtype=np.float64)
    lon = (p[:, 0] + 0.5) / w * 360.0 - 180.0
    lat = 90.0 - (p[:, 1] + 0.5) / h * 180.0
    return np.stack([lon, lat], 1)


def main() -> None:
    geo = np.asarray(
        Image.open(ROOT / "Globe" / "geo.png").convert("RGBA"), dtype=np.float32
    )
    geo = geo[::STEP, ::STEP]
    h, w = geo.shape[:2]
    coast = geo[:, :, 0] - 127.5
    border = geo[:, :, 2] - 127.5
    out = []
    for kind, field, valid in (
        (0, coast, np.ones_like(coast, bool)),
        (1, border, np.abs(border) < 64.0),
    ):
        n_pts = 0
        for line in contour(field, valid):
            p = to_deg(line, w, h)
            ext = max(np.ptp(p[:, 0]), np.ptp(p[:, 1]))
            if ext < MIN_EXTENT_DEG[kind]:
                continue
            p = simplify(p, TOL_DEG * (1.6 if kind else 1.0))
            if len(p) < 2:
                continue
            # long lines split so a polyline holds at most 4000 points (u16 n, and the beam's lists)
            for s in range(0, len(p) - 1, 3999):
                q = p[s : s + 4000]
                out.append((kind, q))
                n_pts += len(q)
        print(
            f"kind {kind}: {sum(1 for k, _ in out if k == kind)} polylines, {n_pts} points"
        )
    # the land map: share of each 2-degree cell that is land (geo R > 128)
    land = (
        np.asarray(Image.open(ROOT / "Globe" / "geo.png").convert("RGBA"))[:, :, 0]
        > 128
    ).astype(np.float32)
    small = Image.fromarray(land * 255.0).resize((180, 90), Image.Resampling.BOX)
    cells = np.asarray(small, dtype=np.float32) / 255.0
    buf = bytearray(struct.pack("<I", len(out)))
    for kind, q in out:
        buf += struct.pack("<BH", kind, len(q))
        ll = np.clip(np.round(q * 180.0), -32767, 32767).astype("<i2")
        buf += ll.tobytes()
    buf += (np.round(cells * 255).astype(np.uint8)).tobytes()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_bytes(bytes(buf))
    print(f"wrote {OUT} ({len(buf)} bytes)")


if __name__ == "__main__":
    main()
