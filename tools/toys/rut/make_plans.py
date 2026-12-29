"""Writes The Rut's gesture plans (toys/rut/plans/duel.json, lock.json): two players' taps and pushes as a
plan's events, which are too many to write by hand.

Run: python3 tools/toys/rut/make_plans.py
"""

import json
from pathlib import Path

PLANS = Path(__file__).resolve().parents[3] / "toys" / "rut" / "plans"
SIZE = [1179, 2556]
PPP = 3
W, H = SIZE[0] / PPP, SIZE[1] / PPP


def taps(seat: str, start: float, end: float, every: float) -> list[dict]:
    out, t = [], start
    while t < end:
        out.append({"t": round(t, 3), "tap": seat})
        t += every
    return out


def plan(desc: str, seconds: float, events: list[dict], shots: list[float]) -> dict:
    events.sort(key=lambda e: e["t"])
    return {
        "_": desc,
        "size": SIZE,
        "ppp": PPP,
        "seconds": seconds,
        "fps": 24,
        "events": events,
        "film": {"from": 0.0, "to": seconds, "every": 0.041666667, "fingers": True},
        "shots": shots,
        "audio": True,
    }


def main() -> None:
    # round one from 3.8 s: the bottom player roars as each roar ends, the top one hammers and chokes;
    # round two from about 14.1 s: both roar in time, neither gives way, they walk and lock (about 24 s),
    # and the bottom one heaves a beat apart while the top one hammers and slips
    duel = [{"t": 0.8, "tap": "bottom"}, {"t": 1.3, "tap": "top"}]
    duel += taps("bottom", 4.0, 9.5, 1.05)
    duel += taps("top", 4.2, 9.5, 0.125)
    duel += taps("bottom", 14.3, 24.2, 1.05)
    duel += taps("top", 14.5, 24.2, 1.05)
    duel += taps("bottom", 24.6, 30.0, 0.6)
    duel += taps("top", 24.7, 30.0, 0.125)
    (PLANS / "duel.json").write_text(
        json.dumps(
            plan(
                "Two players: a touch in each half starts the match. Round one: the bottom player roars as "
                "each roar ends, the top one hammers and chokes, is outroared and runs. Round two: both "
                "roar in time, they walk side by side and lock; the bottom one heaves a beat apart, the top "
                "one hammers, slips and is driven back.",
                31.0,
                duel,
                [2.0, 5.0, 7.0, 9.5, 12.0, 17.0, 22.0, 25.5, 27.0, 29.0],
            )
        )
        + "\n"
    )
    # the same in time from both, then in the lock the top player tires and slows
    lock = [{"t": 0.8, "tap": "bottom"}, {"t": 1.3, "tap": "top"}]
    lock += taps("bottom", 4.0, 14.1, 1.05)
    lock += taps("top", 4.3, 14.1, 1.05)
    lock += taps("bottom", 14.6, 22.0, 0.62)
    lock += taps("top", 14.7, 17.5, 0.62)
    lock += taps("top", 17.5, 22.0, 1.3)
    (PLANS / "lock.json").write_text(
        json.dumps(
            plan(
                "Two players roar in time with each other, so neither gives way: the stags walk side by "
                "side, turn in and lock antlers, and both heave a beat apart; the top player slows, and the "
                "top stag is pushed back, breaks and gallops off.",
                22.0,
                lock,
                [3.0, 6.0, 11.0, 14.8, 16.0, 17.5, 19.0, 20.0, 21.0],
            )
        )
        + "\n"
    )


if __name__ == "__main__":
    main()
