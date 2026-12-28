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


def push(start: float, end: float, x: float, bottom: bool, fid: int) -> list[dict]:
    """A thumb in a half pushing toward the middle in strokes, again and again."""
    out, t = [], start
    y0, y1 = (H * 0.85, H * 0.62) if bottom else (H * 0.15, H * 0.38)
    while t + 0.4 < end:
        out.append({"t": round(t, 3), "down": [x, y0], "id": fid})
        for k in range(1, 7):
            y = y0 + (y1 - y0) * k / 6
            out.append({"t": round(t + 0.05 * k, 3), "move": [x, round(y, 1)], "id": fid})
        out.append({"t": round(t + 0.36, 3), "up": [x, y1], "id": fid})
        t += 0.45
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
    duel = [{"t": 0.8, "tap": "bottom"}, {"t": 1.3, "tap": "top"}]
    duel += taps("bottom", 4.1, 11.0, 0.45)
    duel += taps("top", 4.4, 11.0, 1.2)
    (PLANS / "duel.json").write_text(
        json.dumps(
            plan(
                "Two players: a touch in each half starts the match; after the count-in the bottom player "
                "roars fast, the top one slowly, so the top stag is outroared, turns and runs, and a hind "
                "lies down in the bottom player's heather.",
                12.0,
                duel,
                [0.5, 2.0, 3.6, 5.0, 6.5, 8.0, 9.5, 11.5],
            )
        )
        + "\n"
    )
    lock = [{"t": 0.8, "tap": "bottom"}, {"t": 1.3, "tap": "top"}]
    lock += taps("bottom", 4.1, 11.0, 0.7)
    lock += taps("top", 4.3, 11.0, 0.7)
    lock += push(11.2, 22.0, W * 0.5, True, 7)
    lock.append({"t": 11.2, "down": [W * 0.5, H * 0.2], "id": 8})
    lock.append({"t": 21.9, "up": [W * 0.5, H * 0.2], "id": 8})
    (PLANS / "lock.json").write_text(
        json.dumps(
            plan(
                "Two players roar at the same rate, so neither gives way: the stags walk side by side, turn "
                "in and lock antlers; the bottom player pushes toward the middle stroke after stroke while "
                "the top one only holds, and the top stag is pushed back and runs.",
                22.0,
                lock,
                [3.0, 6.0, 10.5, 12.0, 13.5, 15.0, 17.0, 19.0, 21.0],
            )
        )
        + "\n"
    )


if __name__ == "__main__":
    main()
