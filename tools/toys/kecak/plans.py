"""Writes Kecak's played plans: people round the table tapping their arcs on their own counts.

    python3 tools/toys/kecak/plans.py

The taps are timed from the chant's own clock (toys/kecak/src/chant.rs): a passage starts at the first
touch (pulse 0), the pulse rate rises from RATE[0] to RATE[1] over the passage's forty seconds, and each arc
calls on its voice's three counts of eight (polos 0 3 6, sangsih 1 4 7, sanglot 0 2 5, round the circle
in turn). A tap goes to the middle of the seat's counts, where its `seat<i>` anchor is. Each person is a little early or late, as people are (a seeded jitter), and may stop for a
while (a dropped part). Keep RATE, PASSAGE and VOICES here as they are in the crate.
"""

import json
import math
import random
from pathlib import Path

RATE = (3.6, 4.8)
PASSAGE = 40.0
VOICES = [{0, 3, 6}, {1, 4, 7}, {0, 2, 5}]
# when each passage of the three below begins and a little after its fire reaches the top (the check's
# KECAK_LOG=1 lines, `Go`, and `Point` plus 0.4 s): they stop tapping there. Stopped right at the top, the last
# call or two can fall short of it and the passage runs out (round 3's film held nothing so).
GOS = [1.0, 18.292, 32.042]
TOPS = [14.067, 27.817, 41.067]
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


# the six seats of an upright screen as toy_kit::seats lays them (edge, x, y, w, h as fractions)
SEATS6 = [("bottom", 0.0, 0.75, 1.0, 0.25), ("right", 0.5, 0.5, 0.5, 0.25), ("right", 0.5, 0.25, 0.5, 0.25),
          ("top", 0.0, 0.0, 1.0, 0.25), ("left", 0.0, 0.25, 0.5, 0.25), ("left", 0.0, 0.5, 0.5, 0.25)]
# the ring's half-axes as fractions of the screen, drawn in to leave each strip STRIP_PT across, and the strip's
# edges (toys/kecak/src/game.rs: Ring::new, Ring::strip)
FILL = 0.37
STRIP = (1.06, 1.32)
STRIP_PT = 62.0
MARGIN = 3.0


def seat_point(seat: int, size: tuple[int, int], ppp: float) -> list[float]:
    """Where a seat's counts are on an upright screen, in points, as the toy's `seat<i>` anchor puts them (the ring's
    arc in that seat's part of the screen, its middle, on the counts' row), written out so the check draws the
    fingers in a film."""
    w, h = size[0] / ppp, size[1] / ppp
    def fit(side: float) -> float:
        return max(min(side * FILL, (side * 0.5 - MARGIN - STRIP_PT) / STRIP[0]), side * 0.2)

    cx, cy, ax, ay = w / 2, h / 2, fit(w), fit(h)

    def row(a: float) -> float:
        r = max(math.hypot(math.cos(a) * ax, math.sin(a) * ay), 1.0)
        return 0.5 * (STRIP[0] + max(STRIP[1], STRIP[0] + STRIP_PT / r))

    def at(a: float, s: float) -> tuple[float, float]:
        return cx + math.cos(a) * ax * s, cy + math.sin(a) * ay * s

    def owner(p: tuple[float, float]) -> int:
        for i, (_, x, y, sw, sh) in enumerate(SEATS6):
            if x * w <= p[0] < (x + sw) * w and y * h <= p[1] < (y + sh) * h:
                return i
        return -1

    n = 720
    own = [owner(at(math.tau * k / n, 1.0)) for k in range(n)]
    start = next(k for k in range(n) if own[k] == seat and own[k - 1] != seat)
    length = 0
    while own[(start + length) % n] == seat:
        length += 1
    mid = math.tau * (start + length / 2) / n
    x, y = at(mid, row(mid))
    return [round(x, 2), round(y, 2)]


def taps(seat: int, t0: float, frm: float, to: float, rng: random.Random, sloppy: float,
         rests: tuple[tuple[float, float], ...] = (), miss: float = 0.0) -> list[dict]:
    voice = VOICES[seat % 3]
    out = []
    for n, t in pulse_times(t0, to):
        if t < frm or n % 8 not in voice or any(a <= t < b for a, b in rests):
            continue
        t += rng.gauss(0.0, sloppy)
        if rng.random() < miss or t >= to - 0.05:
            continue
        out.append({"t": round(max(t, frm), 3), "tap": f"seat{seat}"})
    return out


def plan(name: str, note: str, seconds: float, events: list[dict], shots: list, size=(1179, 2556), ppp=3,
         film=True, every=1 / 24, film_from=0.0) -> None:
    events.sort(key=lambda e: e["t"])
    for e in events:
        for k in ("tap", "down", "up"):
            if isinstance(e.get(k), str):
                e[k] = seat_point(int(e[k][4:]), size, ppp)
    p = {"_": note, "size": list(size), "ppp": ppp, "seconds": seconds, "fps": 24, "events": events}
    if film:
        p["film"] = {"from": film_from, "to": seconds, "every": round(every, 9), "fingers": True}
    p["shots"] = shots
    p["audio"] = True
    (PLANS / f"{name}.json").write_text(json.dumps(p) + "\n")


def main() -> None:
    # three people round an iPad: the bottom arc and its two neighbours (one of each voice), three passages
    # in a row; each passage after the first begins by itself, at the times in GOS (from KECAK_LOG=1)
    three = []
    for k, go in enumerate(GOS):
        end = TOPS[k]
        for seat in (0, 1, 5):
            frm = go + (0.0 if (seat == 0 or k > 0) else 0.5)
            # (each person's own seeded jitter, so moving one passage's end doesn't move another's taps)
            # (newcomers: a little early or late, missing one count in ten)
            three += taps(seat, go, frm, end, random.Random(100 * k + seat), 0.06, miss=0.1)
    three = [e for e in three if e["t"] >= GOS[0]]
    # (a tap in the moment after the top, as the leader cries, is a hand still moving: it changes nothing,
    # so the tap check is told)
    for e in three:
        if any(top - 0.4 <= e["t"] < top for top in TOPS):
            e["inert"] = True
    # (copied before the iPad's plan turns the seats into its own points)
    phone = [dict(e) for e in three if e["t"] < TOPS[0]]
    # (half an iPad's size, and filmed only for the third passage's end: the frames are big)
    shots = [{"t": 3.0, "name": "three"}, {"t": GOS[0] + 7.0, "name": "climbing"}, {"t": TOPS[0] - 2.0, "name": "high"},
             {"t": TOPS[0] - 0.4, "name": "top"}, {"t": TOPS[0] + 2.4, "name": "lying"},
             {"t": GOS[1] + 16.0, "name": "second"}, {"t": TOPS[-1] + 1.2, "name": "match"},
             {"t": TOPS[-1] + 6.0, "name": "after"}]
    plan("three", "Three people round an iPad on the table, each keeping the arc nearest them on its own counts: "
         "the calls lock together, the fire climbs, and when it reaches the top the leader cries, the whole "
         "circle's arms go up, the chant stops at once and the men lie back; one of the three lamps round the "
         "fire is lit. The next passage begins by itself; the third held is the match: the fire's greatest "
         "flare and all three lamps blazing, then the men lie back by them. (The film ends before the circle "
         "sits up again, 8.5 s after the match. A tap just after a top, as the leader cries, changes nothing: inert.)",
         round(TOPS[-1] + 8.0, 1), three, shots, size=(1032, 1376), ppp=1, every=1 / 12,
         film_from=round(TOPS[-1] - 9.0, 1))
    # the same three round a phone, through the first passage held (the strips at the sides as wide as a thumb)
    plan("phone", "Three people round a phone flat on the table, through the first passage held: the three seats "
         "sat at are coloured, the rest pencilled; the fire climbs and the first of the three lamps is lit.",
         round(TOPS[0] + 4.0, 1), phone, [{"t": GOS[0] + 6.0, "name": "phone"},
                                                              {"t": TOPS[0] + 1.0, "name": "phone-held"}],
         film=False)
    # the same three, close: each finger held a moment so a still shows all three down together
    rng = random.Random(4)
    held = []
    ident = 10
    for seat in (0, 1, 5):
        for e in taps(seat, GOS[0], GOS[0], 7.0, rng, 0.015):
            ident += 1
            held.append({"t": e["t"], "down": e["tap"], "id": ident})
            held.append({"t": round(e["t"] + 0.24, 3), "up": e["tap"], "id": ident})
    plan("fingers", "Three people's fingers on their three arcs at once, each held a moment: a still of the game "
         "being played.", 7.0, held, [{"t": 5.0, "name": "playing"}], size=(2064, 2752), ppp=2)
    # one person alone: the circle chants every other arc
    rng = random.Random(9)
    alone = taps(0, 1.0, 1.0, 14.0, rng, 0.03, rests=((7.0, 11.0),))
    plan("alone", "One person keeps the bottom arc; the rest of the circle chants the others. Then they stop for a "
         "few seconds: their arc goes quiet, left in pencil, and the fire thins.", 16.0, alone,
         [2.0, 6.0, 10.0, 12.5, 15.5])
    # a person tapping on the wrong counts: clashes
    rng = random.Random(2)
    wrong = taps(0, 1.0, 1.0, 4.0, rng, 0.02)
    wrong += [{"t": e["t"], "tap": "seat0"} for e in taps(1, 1.0, 4.0, 8.0, rng, 0.02)]
    plan("clash", "One person keeps the bottom arc in time, then taps the next arc's counts on their own: "
         "every call clashes, and the fire falls back.", 9.0, wrong, [3.5, 7.5], film=False)


if __name__ == "__main__":
    main()
