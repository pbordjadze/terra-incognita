#!/usr/bin/env python3
"""Taiko's finger marks: draws each scripted touch of a plan on a played film's frames, so a critic watching
the film sees where and when a finger landed and can judge the toy's answer to it (painting-company row 217).

    python3 tools/toys/taiko/fingers.py <out-dir> <plan.json>     # then: bash tools/toys/film.sh <out-dir> <plan.json>

The check's own ring (`"fingers": true`) is white and lasts only while a tap is down (80 ms, two frames at
24 fps), faint on Taiko's cream paper. This marks each point tap of the plan in a blue no print of the toy
uses: a filled fingertip (44 pt) for the first 0.15 s, then a ring that widens and fades over 0.5 s, each
with a white halo so it reads on the black drums too. It rewrites `<out>/film/NNNN.png` in place (play the
plan again for clean frames). Needs Pillow and numpy.
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

BLUE = np.array([40.0, 110.0, 230.0])
WHITE = np.array([255.0, 255.0, 255.0])
DOWN = 0.15
FADE = 0.5


def mark(px: np.ndarray, cx: float, cy: float, age: float, ppp: float) -> None:
    h, w, _ = px.shape
    r0 = 22.0 * ppp
    grow = max(0.0, age - DOWN) / FADE
    r = r0 * (1.0 + 0.8 * grow)
    fade = 1.0 - grow
    lw = 3.0 * ppp
    reach = int(r + 3 * lw)
    x0, x1 = max(0, int(cx) - reach), min(w, int(cx) + reach)
    y0, y1 = max(0, int(cy) - reach), min(h, int(cy) + reach)
    if x0 >= x1 or y0 >= y1:
        return
    ys, xs = np.mgrid[y0:y1, x0:x1]
    d = np.hypot(xs + 0.5 - cx, ys + 0.5 - cy)
    ring = np.clip(1.0 - np.abs(d - r) / lw, 0.0, 1.0)
    halo = np.clip(1.0 - np.abs(d - r) / (lw * 2.2), 0.0, 1.0)
    fill = (d < r).astype(float) * (0.35 if age < DOWN else 0.0)
    region = px[y0:y1, x0:x1].astype(float)
    a_halo = (halo * 0.8 * fade)[..., None]
    region = region * (1 - a_halo) + WHITE * a_halo
    a = (np.maximum(ring * 0.95, fill) * fade)[..., None]
    region = region * (1 - a) + BLUE * a
    px[y0:y1, x0:x1] = np.clip(region, 0, 255).astype(np.uint8)


def main() -> None:
    out, plan_path = Path(sys.argv[1]), Path(sys.argv[2])
    plan = json.loads(plan_path.read_text())
    ppp = float(plan.get("ppp", 3))
    film = plan["film"]
    start, every = float(film.get("from", 0.0)), float(film["every"])
    taps = [(float(e["t"]), e["tap"]) for e in plan["events"] if isinstance(e.get("tap"), list)]
    frames = sorted((out / "film").glob("*.png"))
    marked = 0
    for k, path in enumerate(frames):
        t = start + k * every
        live = [(t - at, p) for at, p in taps if 0.0 <= t - at < DOWN + FADE]
        if not live:
            continue
        px = np.array(Image.open(path).convert("RGB"))
        for age, p in live:
            mark(px, p[0] * ppp, p[1] * ppp, age, ppp)
        Image.fromarray(px).save(path)
        marked += 1
    print(f"fingers: {len(taps)} touches marked on {marked} of {len(frames)} frames")


if __name__ == "__main__":
    main()
