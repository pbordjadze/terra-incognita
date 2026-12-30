#!/usr/bin/env python3
"""Taiko's finger marks: draws each scripted touch of a plan on a played film's frames, so a critic watching
the film sees where and when a finger landed and can judge the toy's answer to it (painting-company row 217).

    python3 tools/toys/taiko/fingers.py <out-dir> <plan.json>     # then: bash tools/toys/film.sh <out-dir> <plan.json>

The check's own ring (`"fingers": true`) is white and lasts only while a tap is down (80 ms, two frames at
24 fps), faint on Taiko's cream paper. This marks each point tap of the plan as a fingertip pressed on the
glass: a translucent grey pad (32 by 40 pt) with a fingerprint's ridges, for 0.2 s, fading over 0.15 s.
It is grey and photographic on purpose, so it reads as the player's finger over the page, not as a mark
the print makes (a critic took round 2's blue ring for the toy's own). It rewrites `<out>/film/NNNN.png`
in place (play the plan again for clean frames). Needs Pillow and numpy.
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

PAD = np.array([70.0, 66.0, 62.0])
RIDGE = np.array([30.0, 28.0, 26.0])
DOWN = 0.2
FADE = 0.15


def mark(px: np.ndarray, cx: float, cy: float, age: float, ppp: float) -> None:
    h, w, _ = px.shape
    rx, ry = 16.0 * ppp, 20.0 * ppp
    fade = 1.0 - max(0.0, age - DOWN) / FADE
    reach = int(ry + 2 * ppp)
    x0, x1 = max(0, int(cx) - reach), min(w, int(cx) + reach)
    y0, y1 = max(0, int(cy) - reach), min(h, int(cy) + reach)
    if x0 >= x1 or y0 >= y1:
        return
    ys, xs = np.mgrid[y0:y1, x0:x1]
    # the pad sits a little below the point it presses, as a fingertip's does
    e = np.hypot((xs + 0.5 - cx) / rx, (ys + 0.5 - cy - 0.15 * ry) / ry)
    pad = np.clip((1.0 - e) * 6.0, 0.0, 1.0)
    ridges = (0.5 + 0.5 * np.cos(e * 9.0 * np.pi)) * pad * np.clip(1.0 - e, 0.0, 1.0)
    region = px[y0:y1, x0:x1].astype(float)
    a = (pad * 0.38 * fade)[..., None]
    region = region * (1 - a) + PAD * a
    a = (ridges * 0.35 * fade)[..., None]
    region = region * (1 - a) + RIDGE * a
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
