#!/usr/bin/env python3
"""Writes a chaos plan for Calving: a long run of random taps, drags, holds, pinches, shakes and switch
flips all over the screen, to show the toy survives a child (no panic, no NaN reset loop, the frame time
held). Seeded, so a failure replays.

    python3 tools/toys/calving/chaos.py [seed] [seconds] > /tmp/chaos.json
    cd toys && cargo build --release -p calving && \
        target/release/calving-check play /tmp/chaos.json build/calving/chaos --no-tap-check

Then read the log's "worst frame" line and look at the shots (one every ten seconds).
"""

import json
import random
import sys


def plan(seed: int, seconds: float) -> dict:
    r = random.Random(seed)
    w, h = 393, 852
    events: list[dict] = []
    t = 0.3
    while t < seconds - 1.0:
        k = r.random()
        p = [round(r.uniform(5, w - 5)), round(r.uniform(5, h - 5))]
        if p[0] > w - 70 and p[1] > h - 90:
            # never the info mark's corner: the sheet's state is the plan's to keep
            p[1] -= 100
        if k < 0.35:
            events.append({"t": round(t, 2), "tap": p, "inert": True})
        elif k < 0.55:
            q = [round(r.uniform(5, w - 5)), round(r.uniform(5, h - 5))]
            events.append({"t": round(t, 2), "drag": [p, q], "for": round(r.uniform(0.1, 1.5), 2), "inert": True})
        elif k < 0.62:
            events.append({"t": round(t, 2), "hold": p, "for": round(r.uniform(0.2, 2.0), 2), "inert": True})
        elif k < 0.68:
            q = [p[0] + 60, p[1]]
            events.append({"t": round(t, 2), "pinch": [p, q], "to": round(r.uniform(0.5, 2.5), 2), "for": 0.4, "inert": True})
        elif k < 0.78:
            events.append({"t": round(t, 2), "shake": True})
        elif k < 0.9:
            # "berg" is left out: there may be none afloat to name
            for anchor in ["front", "serac", "water"]:
                if r.random() < 0.5:
                    events.append({"t": round(t, 2), "tap": anchor, "inert": True})
                    t += 0.05
        else:
            # the sheet opened for the flip and shut after, with the scene left alone round it
            t += 2.0
            events.append({"t": round(t, 2), "tap": "switches", "inert": True})
            t += 0.3
            events.append({"t": round(t, 2), "switch": [r.randrange(4), r.random() < 0.5]})
            t += 0.3
            events.append({"t": round(t, 2), "tap": "switches", "inert": True})
            t += 0.3
        # a drag or hold runs to its end before the next touch
        t += r.expovariate(4.0) + (events[-1].get("for", 0.0) if events else 0.0)
    shots = [{"t": float(s), "name": f"t{s:03d}"} for s in range(10, int(seconds) + 1, 10)]
    return {"_": f"Chaos, seed {seed}: random touches, shakes and switch flips.", "size": [590, 1278],
            "ppp": 1.5, "seconds": seconds, "fps": 30, "events": events, "shots": shots}


if __name__ == "__main__":
    seed = int(sys.argv[1]) if len(sys.argv) > 1 else 1
    secs = float(sys.argv[2]) if len(sys.argv) > 2 else 90.0
    json.dump(plan(seed, secs), sys.stdout)
