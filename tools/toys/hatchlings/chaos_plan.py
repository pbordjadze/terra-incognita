"""Writes a pointer-storm plan for a toy's headless check, until the kit's own `chaos` subcommand lands:
hundreds of taps, drags, pinches and stray finger ids at random points on and off the screen, a garbage
restore string, for 30 s. Play it at odd sizes too; the check must finish without a panic.

    python3 tools/toys/hatchlings/chaos_plan.py /tmp/chaos.json [seed]
    cd toys && target/release/hatchlings-check play /tmp/chaos.json /tmp/chaos --size 4x4 --ppp 1
"""

import json
import random
import sys


def plan(seed: int) -> dict:
    rnd = random.Random(seed)
    events = []
    t = 0.2

    def p() -> list[float]:
        return [rnd.uniform(-200, 600), rnd.uniform(-300, 1200)]

    while t < 29:
        k = rnd.random()
        at = round(t, 3)
        if k < 0.3:
            events.append({"t": at, "tap": p(), "inert": True})
        elif k < 0.5:
            events.append(
                {"t": at, "drag": [p(), p()], "to": round(t + 0.3, 3), "inert": True}
            )
        elif k < 0.6:
            events.append(
                {"t": at, "pinch": [p(), p()], "to": round(t + 0.3, 3), "inert": True}
            )
        elif k < 0.75:
            events.append(
                {"t": at, "down": p(), "id": rnd.randint(1, 9), "inert": True}
            )
        elif k < 0.9:
            events.append(
                {"t": at, "move": p(), "id": rnd.randint(1, 9), "inert": True}
            )
        else:
            events.append({"t": at, "up": p(), "id": rnd.randint(1, 9), "inert": True})
        t += rnd.uniform(0.005, 0.08)
    return {
        "size": [590, 1278],
        "ppp": 1.5,
        "seconds": 30,
        "fps": 30,
        "restore": "\u0000garbage{{[not json",
        "events": events,
        "shots": [{"t": 29.5, "name": "after"}],
    }


if __name__ == "__main__":
    seed = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    with open(sys.argv[1], "w") as f:
        json.dump(plan(seed), f)
