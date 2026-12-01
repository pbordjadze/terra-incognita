"""A chaos plan for The Brocken Spectre: random taps, drags, holds, shakes and switch flips for a few
minutes, at a small size, so the check plays the toy through what a restless finger does.

    python3 tools/toys/brocken/chaos_plan.py [seconds] [seed] > /tmp/chaos.json
    (cd toys && cargo run --release -p brocken --bin brocken-check -- play /tmp/chaos.json /tmp/chaos)

The check fails on any GPU validation error; look at the shots for black or blown frames. The stage's
own hour-long chaos test is `cargo test --release -p brocken` (toys/brocken/tests/chaos.rs).
"""

import json
import random
import sys


def main():
    seconds = float(sys.argv[1]) if len(sys.argv) > 1 else 180.0
    rnd = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 7)
    events = []
    t = 0.5
    sheet_open = False
    while t < seconds - 2:
        k = rnd.random()
        p = [rnd.uniform(5, 388), rnd.uniform(5, 845)]
        if sheet_open:
            events.append({"t": round(t, 2), "switch": [rnd.randrange(3), rnd.random() < 0.5]})
            events.append({"t": round(t + 0.3, 2), "tap": [196, 120], "inert": True})
            sheet_open = False
        elif k < 0.3:
            events.append({"t": round(t, 2), "tap": p, "inert": True})
        elif k < 0.6:
            q = [rnd.uniform(5, 388), rnd.uniform(5, 845)]
            events.append({"t": round(t, 2), "drag": [p, q], "for": round(rnd.uniform(0.05, 3.0), 2), "inert": True})
        elif k < 0.75:
            events.append({"t": round(t, 2), "hold": p, "for": round(rnd.uniform(0.2, 4.0), 2), "inert": True})
        elif k < 0.85:
            events.append({"t": round(t, 2), "shake": True})
        else:
            events.append({"t": round(t, 2), "tap": "rules"})
            sheet_open = True
        t += rnd.uniform(0.3, 5.0)
    plan = {
        "_": "Chaos: a restless finger for a few minutes (tools/toys/brocken/chaos_plan.py).",
        "size": [393, 852],
        "ppp": 1,
        "seconds": seconds,
        "fps": 30,
        "events": events,
        "shots": [round(seconds * f, 1) for f in (0.2, 0.4, 0.6, 0.8, 0.99)],
        "audio": True,
    }
    json.dump(plan, sys.stdout)


if __name__ == "__main__":
    main()
