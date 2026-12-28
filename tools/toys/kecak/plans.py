"""Writes Kecak's played plans: people round the table tapping their arcs on their own counts.

    python3 tools/toys/kecak/plans.py

The taps are timed from the chant's own clock (toys/kecak/src/chant.rs): a passage starts at the first
touch (pulse 0), the pulse rate rises from RATE[0] to RATE[1] over the passage's minute, and each arc
calls on its voice's three counts of eight (polos 0 3 6, sangsih 1 4 7, sanglot 0 2 5, round the circle
in turn). Each person is a little early or late, as people are (a seeded jitter), and may stop for a
while (a dropped part). Keep RATE, PASSAGE and VOICES here as they are in the crate.
"""

import json
import math
import random
from pathlib import Path

RATE = (4.8, 7.2)
PASSAGE = 60.0
VOICES = [{0, 3, 6}, {1, 4, 7}, {0, 2, 5}]
# when the fire reaches the top for the three below (seen in the check, KECAK_LOG=1): they stop there
TOP = 29.4
# the outer row of men (toys/kecak/src/disc.rs ROWS)
OUTER_ROW = 0.69
PLANS = Path(__file__).resolve().parents[3] / "toys" / "kecak" / "plans"


def pulse_times(t0: float, until: float) -> list[tuple[int, float]]:
    """(pulse, time) of every pulse from a passage started at t0, up to `until` (s)."""
    a, b = RATE[0], (RATE[1] - RATE[0]) / PASSAGE
    out = []
    n = 0
    while True:
        # pos(tau) = a tau + b tau^2 / 2 = n
        tau = (-a + (a * a + 2.0 * b * n) ** 0.5) / b
        if t0 + tau > until:
            return out
        out.append((n, t0 + tau))
        n += 1


def seat_point(seat: int, size: tuple[int, int], ppp: float) -> list[float]:
    """Where a seat's arc is on the screen, in points: as the crate's `Seats` and `disc::seat_point` place it (the
    outer row's radius along the arc's middle), written out so the check draws the fingers in a film."""
    w, h = size[0] / ppp, size[1] / ppp
    radius = 0.5 * w / 0.935 if h > w * 1.6 else 0.5 * min(w, h) * 0.97
    a = math.tau * 0.25 + math.tau * seat / 6
    r = OUTER_ROW * radius
    return [round(w * 0.5 + math.cos(a) * r, 2), round(h * 0.5 + math.sin(a) * r, 2)]


def taps(seat: int, t0: float, frm: float, to: float, rng: random.Random, sloppy: float,
         rests: tuple[tuple[float, float], ...] = ()) -> list[dict]:
    voice = VOICES[seat % 3]
    out = []
    for n, t in pulse_times(t0, to):
        if t < frm or n % 8 not in voice or any(a <= t < b for a, b in rests):
            continue
        t += rng.gauss(0.0, sloppy)
        out.append({"t": round(max(t, frm), 3), "tap": f"seat{seat}"})
    return out


def plan(name: str, note: str, seconds: float, events: list[dict], shots: list, size=(1179, 2556), ppp=3,
         film=True) -> None:
    events.sort(key=lambda e: e["t"])
    for e in events:
        for k in ("tap", "down", "up"):
            if isinstance(e.get(k), str):
                e[k] = seat_point(int(e[k][4:]), size, ppp)
    p = {"_": note, "size": list(size), "ppp": ppp, "seconds": seconds, "fps": 24, "events": events}
    if film:
        p["film"] = {"from": 0.0, "to": seconds, "every": 0.041666667, "fingers": True}
    p["shots"] = shots
    p["audio"] = True
    (PLANS / f"{name}.json").write_text(json.dumps(p) + "\n")


def main() -> None:
    rng = random.Random(4)
    t0 = 1.0
    # three people round an iPad: the bottom, the upper right and the upper left arcs (one of each voice)
    three = []
    for seat in (0, 1, 5):
        three += taps(seat, t0, t0 + (0.0 if seat == 0 else 0.5), TOP, rng, 0.025)
    three = [e for e in three if e["t"] >= t0]
    plan("three", "Three people round an iPad on the table, each keeping the arc nearest them on its own counts: "
         "the calls lock together, the fire climbs, and when it reaches the top the leader cries, the whole "
         "circle's arms go up, the chant stops at once and the men lie back; a small flame is painted on "
         "the margin. Then the circle sits up and chants again by itself.", 41.0, three,
         [{"t": 3.0, "name": "three"}, {"t": 15.0, "name": "climbing"}, {"t": 27.0, "name": "high"},
          {"t": TOP + 1.0, "name": "top"}, {"t": TOP + 3.4, "name": "lying"}, {"t": 39.0, "name": "again"}],
         size=(2064, 2752), ppp=2)
    # the same three, close: each finger held a moment so a still shows all three down together
    rng = random.Random(4)
    held = []
    ident = 10
    for seat in (0, 1, 5):
        for e in taps(seat, t0, t0, 7.0, rng, 0.015):
            ident += 1
            held.append({"t": e["t"], "down": e["tap"], "id": ident})
            held.append({"t": round(e["t"] + 0.24, 3), "up": e["tap"], "id": ident})
    plan("fingers", "Three people's fingers on their three arcs at once, each held a moment: a still of the game "
         "being played.", 7.0, held, [{"t": 5.0, "name": "playing"}], size=(2064, 2752), ppp=2)
    # one person alone: the circle chants every other arc
    rng = random.Random(9)
    alone = taps(0, t0, t0, 14.0, rng, 0.03, rests=((8.0, 11.0),))
    plan("alone", "One person keeps the bottom arc; the rest of the circle chants the others. Then they stop for a "
         "few seconds: their arc goes quiet, and the fire thins.", 16.0, alone, [2.0, 6.0, 9.5, 12.5, 15.5])
    # a person tapping on the wrong counts: clashes
    rng = random.Random(2)
    wrong = taps(0, t0, t0, 4.0, rng, 0.02)
    wrong += [{"t": round(e["t"] + 0.0, 3), "tap": "seat0"} for e in taps(1, t0, 4.0, 8.0, rng, 0.02)]
    plan("clash", "One person keeps the bottom arc in time, then taps the next arc's counts on their own: "
         "every call clashes, and the fire falls back.", 9.0, wrong, [3.5, 7.5], film=False)


if __name__ == "__main__":
    main()
