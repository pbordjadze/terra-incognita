#!/usr/bin/env python3
"""How soon each touch of a plan shows on screen: its film against the same plan's film with no touches.

    python3 tools/toys/cranes/touch_latency.py <plan.json> <out-dir with touches> <out-dir without>

Make the second by playing a copy of the plan with "events": [] (the toy and the camera's grain are seeded, so the
two films match frame for frame until a touch changes something). For each finger event (tap, hold, drag) it finds
the first film frame at or after the finger came down in which the two films differ, away from the finger mark the
check draws, and prints the delay in milliseconds (the film's frame interval is the resolution). A frame-to-frame
difference would not do: the grain, the gate's weave and each drawing's registration move every pixel every frame.
The plan's "film" must start at 0.
"""

import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image


def frame(d: Path, i: int) -> np.ndarray:
    return np.asarray(Image.open(d / "film" / f"{i:04d}.png").convert("L"), dtype=np.float32)


def differ(a: np.ndarray, b: np.ndarray, at: tuple[float, float] | None, ppp: float) -> float:
    d = np.abs(a - b) > 24.0
    if at is not None:
        # leave out the check's finger mark
        y0, x0 = int(at[1] * ppp), int(at[0] * ppp)
        r = int(36 * ppp)
        d[max(0, y0 - r) : y0 + r, max(0, x0 - r) : x0 + r] = False
    return float(d.mean())


def main() -> None:
    plan = json.loads(Path(sys.argv[1]).read_text())
    touched, untouched = Path(sys.argv[2]), Path(sys.argv[3])
    every = plan["film"]["every"]
    ppp = plan.get("ppp", 3)
    count = len(list((touched / "film").glob("*.png")))
    for e in plan.get("events", []):
        kind = next((k for k in ("tap", "hold", "drag") if k in e), None)
        if kind is None:
            continue
        place = e[kind][0] if kind == "drag" else e[kind]
        at = tuple(place) if isinstance(place, list) else None
        k = int(np.ceil(e["t"] / every - 1e-6))
        shown = None
        for j in range(12):
            if k + j >= count:
                break
            if differ(frame(touched, k + j), frame(untouched, k + j), at, ppp) > 0.0005:
                shown = max((k + j) * every - e["t"], 0.0)
                break
        what = f"{kind} at {e['t']:.2f} s"
        print(f"{what}: " + (f"{shown * 1000:.0f} ms" if shown is not None else "nothing in half a second"))


if __name__ == "__main__":
    main()
