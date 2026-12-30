#!/usr/bin/env python3
"""Writes Crickets' plans whose taps must follow the chorus's beat: `room.json` (a TV and three phones) and
`start.json` (a phone alone). The beat's cycle comes from Dolbear's rate at the night's temperature, as
`toys/crickets/src/chorus.rs` cools it (76 °F at dusk toward 56 °F, e^(-2.6 n) over a 150 s night), so a
finger tapping these times keeps the field's rate as the night slows it; the field falls onto the
players' beat by listening, as Walker's crickets do.

    python3 tools/toys/crickets/plans.py            # rewrites toys/crickets/plans/{room,start}.json

Keep DUSK_F, LATE_F and NIGHT_S in step with chorus.rs.
"""

import json
import math
import random
from pathlib import Path

DUSK_F, LATE_F, NIGHT_S = 76.0, 56.0, 150.0
PLANS = Path(__file__).resolve().parents[3] / "toys" / "crickets" / "plans"


def period(t: float) -> float:
    """The field's cycle (s) at the keeper's time t."""
    air = LATE_F + (DUSK_F - LATE_F) * math.exp(-2.6 * min(t / NIGHT_S, 1.0))
    return 60.0 / max(40.0 + 4.0 * (air - 50.0), 40.0)


def taps(
    start: float, end: float, jitter: float = 0.0, seed: int = 1, beat0: float = 3.0
) -> list[dict]:
    """Taps on one beat (the beat that falls at beat0, as the first phone set it) from start to end (s),
    each a little off by up to `jitter` of a cycle: phones in one room tap on one beat."""
    rng = random.Random(seed)
    out, t = [], beat0
    while t < end:
        p = period(t)
        if t >= start:
            out.append(
                {"t": round(t + rng.uniform(-jitter, jitter) * p, 3), "tap": "me"}
            )
        t += p
    return out


def film(to: float) -> dict:
    return {"from": 0.0, "to": to, "every": 0.0417}


def room() -> dict:
    return {
        "_": (
            "Round one big screen: a TV shows the field and its code; three phones join a second apart, each a "
            "cricket of its own colour and mark. The first taps on the beat throughout; the second taps raggedly "
            "at first, then in time, its line drops at 10 s and comes back; the third taps a few in time, stops "
            "(and the band and the count drop with it), and leaves at 13 s, its cricket hopping off its leaf."
        ),
        "size": [1920, 1080],
        "ppp": 1.5,
        "seconds": 20,
        "fps": 24,
        "events": [{"t": 0.5, "together": "start"}],
        "shots": [
            {"t": 1.0, "name": "waiting"},
            {"t": 9.6, "name": "three"},
            {"t": 13.4, "name": "one-leaving"},
            {"t": 17.5, "name": "two-in-time"},
        ],
        "film": film(20.0),
        "audio": True,
        "pads": [
            {
                "events": [{"t": 1.5, "together": "join"}] + taps(3.0, 19.5),
                "shots": [{"t": 2.5, "name": "joined"}, {"t": 9.6, "name": "playing"}],
                "film": film(20.0),
            },
            {
                "events": [{"t": 2.5, "together": "join"}]
                + taps(4.0, 6.5, jitter=0.35, seed=2)
                + taps(6.5, 10.0, seed=3)
                + [{"t": 10.0, "together": "drop"}]
                + taps(12.2, 19.5, seed=4),
                "shots": [{"t": 9.6, "name": "playing"}, {"t": 11.0, "name": "lost"}],
                "film": film(20.0),
            },
            {
                "events": [{"t": 4.0, "together": "join"}]
                + taps(5.5, 8.2, seed=5)
                + [{"t": 13.0, "together": "leave"}],
                "shots": [{"t": 9.6, "name": "resting"}],
                "film": film(20.0),
            },
        ],
    }


def start() -> dict:
    return {
        "_": (
            "Left alone from the opening on a phone: the field's crickets already chirping as one on the turning "
            "set; from 4 s a finger taps on the beat and the band comes in with it."
        ),
        "size": [1179, 2556],
        "ppp": 3,
        "seconds": 12,
        "fps": 24,
        "events": taps(4.0, 11.5, beat0=4.0),
        "shots": [0.1, 2.0, 7.0, 11.5],
        "film": film(12.0),
        "audio": True,
    }


def main() -> None:
    for name, plan in [("room", room()), ("start", start())]:
        (PLANS / f"{name}.json").write_text(json.dumps(plan, indent=1) + "\n")


if __name__ == "__main__":
    main()
