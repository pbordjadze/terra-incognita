#!/usr/bin/env python3
"""The Königssee at the Echowand, from OpenStreetMap: where the boat stops, the shore round it, which of
the shore is bare rock, and the echo that shore sends back (painting-company row 217).

Run: python3 tools/toys/echowand/lake.py [--cache <dir>] [--sound 343]
Writes toys/echowand/src/lake.rs (generated: never hand-edit).

How: the OSM API's map call for a box round the lake's narrows (© OpenStreetMap contributors, ODbL). The
lake is relation 56916 (natural=water, Königssee); the boat's line is the ferry route relation 444158
(Seelände to St. Bartholomä and Salet). The boat stops on that line abreast of the Echowand, the bare rock
on the west shore at about 47.5765 N (the shore point nearest the rock's centre, and the route point
nearest that). The shore is cut into 10 m pieces; a piece within 90 m of a natural=cliff or
natural=bare_rock way is rock, the rest wooded slope. Each piece sends back to the boat
  gain = reflectivity * length * cos(angle)^4 / r^2
(rough rock scatters in a broad lobe round its normal; spreading out and back), at delay 2r/c. The pieces'
returns are summed into 4 ms bins, then the bins into the few strongest taps (each a cluster's
energy-weighted delay, its summed gain and its mean bearing). The second, fainter return is the sound
crossing the lake to the far shore and back to the wall (a second-order path, the same sum on the image of
the boat in the wall). Everything is in metres east and north of the boat, with the camera looking at the
wall.
"""

import argparse
import itertools
import math
import os
import urllib.request
import xml.etree.ElementTree as ET

BOX = (12.970, 47.560, 13.005, 47.590)
URL = "https://api.openstreetmap.org/api/0.6/map?bbox={},{},{},{}".format(*BOX)
LAKE, ROUTE = "56916", "444158"
WALL_LAT = 47.5765
OUT = os.path.join(
    os.path.dirname(__file__), "..", "..", "..", "toys", "echowand", "src", "lake.rs"
)


def load(cache):
    path = os.path.join(cache, "koenigssee-osm.xml")
    if not os.path.exists(path):
        os.makedirs(cache, exist_ok=True)
        req = urllib.request.Request(URL, headers={"User-Agent": "terra-toys-build"})
        with urllib.request.urlopen(req, timeout=120) as r, open(path, "wb") as f:
            f.write(r.read())
    return ET.parse(path).getroot()


def tags(e):
    return {t.get("k"): t.get("v") for t in e.findall("tag")}


def parse(root):
    """The lake's outer shore as pieces between nodes, the rock's nodes and the route's, as (lat, lon)."""
    nodes = {
        n.get("id"): (float(n.get("lat") or 0), float(n.get("lon") or 0))
        for n in root.iter("node")
    }
    ways = {w.get("id"): w for w in root.iter("way")}
    rels = {r.get("id"): r for r in root.iter("relation")}

    def pts(w):
        return [nodes[n.get("ref")] for n in w.findall("nd") if n.get("ref") in nodes]

    shore = []
    for m in rels[LAKE].findall("member"):
        if m.get("type") == "way" and m.get("ref") in ways and m.get("role") == "outer":
            p = pts(ways[m.get("ref")])
            shore += list(itertools.pairwise(p))
    rock = [
        q
        for w in ways.values()
        if tags(w).get("natural") in ("cliff", "bare_rock")
        for q in pts(w)
    ]
    route = []
    for m in rels[ROUTE].findall("member"):
        if m.get("type") == "way" and m.get("ref") in ways:
            route += pts(ways[m.get("ref")])
    return shore, rock, route


def pieces_of(shore, rockl, local):
    """The shore in 10 m pieces (ends, middle, whether rock), in metres round the boat."""
    pieces = []
    for p0, p1 in shore:
        a0, a1 = local(p0), local(p1)
        n = max(1, int(math.dist(a0, a1) / 10.0))
        for i in range(n):
            t0, t1 = i / n, (i + 1) / n
            q0 = (a0[0] + (a1[0] - a0[0]) * t0, a0[1] + (a1[1] - a0[1]) * t0)
            q1 = (a0[0] + (a1[0] - a0[0]) * t1, a0[1] + (a1[1] - a0[1]) * t1)
            m = ((q0[0] + q1[0]) / 2, (q0[1] + q1[1]) / 2)
            pieces.append((q0, q1, m, any(math.dist(m, r) < 90.0 for r in rockl)))
    return pieces


def returns(src, pieces, segs, sound):
    """Each shore piece's return to `src` (a point) over open water, as (delay, gain, bearing, distance)."""
    out = []
    for q0, q1, m, is_rock in pieces:
        d = (m[0] - src[0], m[1] - src[1])
        r = math.hypot(*d)
        if r < 30.0 or r > 1600.0 or any(cross(src, m, p, q) for p, q in segs):
            continue
        seg = math.dist(q0, q1)
        nx, ny = (q1[1] - q0[1]) / seg, -(q1[0] - q0[0]) / seg
        c = abs(nx * d[0] + ny * d[1]) / r
        refl = 0.85 if is_rock else 0.12
        out.append(
            (2.0 * r / sound, refl * seg * c**4 / (r * r), math.atan2(d[0], d[1]), r)
        )
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cache", default="/tmp/echowand-cache")
    ap.add_argument(
        "--sound", type=float, default=343.0, help="speed of sound, m/s (20 °C)"
    )
    a = ap.parse_args()
    shore, rock, route = parse(load(a.cache))
    kx, ky = 111320.0 * math.cos(math.radians(WALL_LAT)), 110950.0
    # the Echowand: the west shore at its latitude; the boat: the route's point abreast of it
    west = min(
        (q for s in shore for q in s if abs(q[0] - WALL_LAT) < 0.0008),
        key=lambda q: q[1],
    )
    boat = min(route, key=lambda q: abs(q[0] - west[0]) + 0.3 * abs(q[1] - west[1]))

    def local(q):
        return (q[1] * kx - boat[1] * kx, q[0] * ky - boat[0] * ky)

    pieces = pieces_of(shore, [local(q) for q in rock], local)
    segs = [(local(p0), local(p1)) for p0, p1 in shore]
    first = returns((0.0, 0.0), pieces, segs, a.sound)
    # the wall's normal through the boat: the bearing of the strongest single return
    main_ret = max(first, key=lambda x: x[1])
    taps = cluster(first)
    # the second order: out to the wall, from the wall to a piece and back, and the wall to the boat
    # (so it arrives from the wall)
    wall = (main_ret[3] * math.sin(main_ret[2]), main_ret[3] * math.cos(main_ret[2]))
    second = [
        (main_ret[0] + d, g * main_ret[1] * 4.0, main_ret[2], r)
        for d, g, _, r in returns(wall, pieces, segs, a.sound)
    ]
    second = [x for x in second if x[0] > main_ret[0] + 0.5]
    taps += cluster(second)[:2]
    taps.sort()
    g0 = max(t[1] for t in taps)
    write(
        a,
        boat,
        west,
        main_ret,
        [(d, g / g0, b) for d, g, b in taps],
        len(pieces),
        sum(1 for p in pieces if p[3]),
    )


def cross(a, b, c, d):
    def o(p, q, r):
        return (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])

    o1, o2, o3, o4 = o(a, b, c), o(a, b, d), o(c, d, a), o(c, d, b)
    # (touching the piece itself at its midpoint doesn't count)
    return o1 * o2 < -1e-6 and o3 * o4 < -1e-6


def cluster(rets, gap=0.06, most=6):
    """Returns into taps: 4 ms bins, then runs of bins closer than `gap` s, strongest first."""
    if not rets:
        return []
    bins = {}
    for d, g, b, _ in rets:
        k = int(d / 0.004)
        e = bins.setdefault(k, [0.0, 0.0, 0.0])
        e[0] += g
        e[1] += g * d
        e[2] += g * b
    ks = sorted(bins)
    groups, cur = [], [ks[0]]
    for k in ks[1:]:
        if (k - cur[-1]) * 0.004 <= gap:
            cur.append(k)
        else:
            groups.append(cur)
            cur = [k]
    groups.append(cur)
    taps = []
    for gr in groups:
        g = sum(bins[k][0] for k in gr)
        taps.append(
            (sum(bins[k][1] for k in gr) / g, g, sum(bins[k][2] for k in gr) / g)
        )
    taps.sort(key=lambda t: -t[1])
    return taps[:most]


def write(a, boat, west, main_ret, taps, n, nrock):
    lines = [
        "//! Generated by tools/toys/echowand/lake.py from OpenStreetMap (© OpenStreetMap contributors, ODbL):",
        "//! the boat's stop on the ferry line abreast of the Echowand and the echo its shore sends back.",
        "//! Never hand-edit; run the script.",
        "",
        "/// The boat's stop (lat, lon): the ferry route's point abreast of the Echowand.",
        f"pub const BOAT: (f64, f64) = ({boat[0]:.6f}, {boat[1]:.6f});",
        "/// The Echowand's foot on the west shore (lat, lon).",
        f"pub const WALL: (f64, f64) = ({west[0]:.6f}, {west[1]:.6f});",
        "/// The wall's strongest return: its distance (m) and bearing from the boat (radians from north).",
        f"pub const WALL_M: f64 = {main_ret[3]:.1f};",
        f"pub const WALL_BEARING: f64 = {main_ret[2]:.4f};",
        "/// The speed of sound the delays were made with (m/s).",
        f"pub const SOUND: f64 = {a.sound:.1f};",
        f"/// Shore pieces summed: {n}, of them rock: {nrock}.",
        "/// The echo's taps: delay (s), gain (the strongest 1), bearing (radians from north).",
        f"pub const TAPS: [(f64, f64, f64); {len(taps)}] = [",
    ]
    for d, g, b in taps:
        lines.append(f"    ({d:.4f}, {g:.3e}, {b:.4f}),")
    lines.append("];")
    with open(OUT, "w") as f:
        f.write("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
