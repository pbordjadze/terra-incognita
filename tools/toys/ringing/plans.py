#!/usr/bin/env python3
"""Ringing's played plans: fingers on the ropes at the moments the touch asks for them, as people round the
table would pull (each a little early or late, the same way each time). The touch's timing mirrors
toys/ringing/src/tower.rs (a beat of 0.25 s, a beat's gap before each handstroke row, two rows of rounds,
the plain hunt on eight until it comes round, rounds to a backstroke, stand); the toy opens with its first
blow at 0.3 s.

    python3 tools/toys/ringing/plans.py      # writes toys/ringing/plans/party.json, phone.json, lost.json, alone.json

Then play one: cd toys && cargo run --release -p ringing --bin ringing-check -- play ringing/plans/party.json out
"""

import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PLANS = ROOT / "toys" / "ringing" / "plans"
N = 8
BEAT = 0.25
T0 = 0.3


def touch_rows() -> list[list[int]]:
    rows = [list(range(N)) for _ in range(2)]
    r = list(range(N))
    for step in range(1, 17):
        start = 0 if step % 2 == 1 else 1
        r = r[:]
        for i in range(start, N - 1, 2):
            r[i], r[i + 1] = r[i + 1], r[i]
        rows.append(r)
    came = len(rows) - 1
    stand = came + 1
    if stand % 2 == 1:
        stand += 1
    while len(rows) < stand:
        rows.append(list(range(N)))
    return rows


def ideals(bell: int) -> list[float]:
    """Each blow's moment for `bell`, in the toy's opening touch."""
    out = []
    start = T0
    for i, row in enumerate(touch_rows()):
        if i > 0:
            start += (N + (1 if i % 2 == 0 else 0)) * BEAT
        out.append(start + row.index(bell) * BEAT)
    return out


def grip(bell: int, size: list[float]) -> list[float]:
    """Where a bell's ringer's hands are, in points (toys/ringing/src/scene.rs: View::grip): the ropes round
    the circle from the treble at the bottom left, the hands at 0.8 / 1.06 of the half screen out."""
    a = math.pi * 0.5 + math.pi / 8 + bell * 2 * math.pi / N
    k = 0.8 / 1.06
    return [
        round(size[0] / 2 + math.cos(a) * k * size[0] / 2, 1),
        round(size[1] / 2 + math.sin(a) * k * size[1] / 2, 1),
    ]


def taps(
    bell: int,
    lean: float,
    upto: float,
    every: int = 1,
    size: list[float] | None = None,
    slip: int = 0,
) -> list[dict]:
    """A finger down on the rope at each blow (a pull), held a little as a hand stays on the sally; with
    `slip`, every slip-th blow comes an eighth of a second late (struck out of its time)."""
    # a point where one is given (the film draws a finger only at a point), else the toy's own name for it
    anchor = grip(bell, size) if size else f"bell-{bell + 1}"
    return [
        {
            "t": round(t + lean + (0.13 if slip and k % slip == slip - 1 else 0.0), 3),
            "hold": anchor,
            "dur": 1.8,
        }
        for k, t in enumerate(ideals(bell))
        if t < upto and k % every == 0
    ]


def party_plan(size: list[int], ppp: int) -> dict:
    """Three people round the table on the 2nd, 5th and 7th, from the fourth blow on, to the stand; the
    7th's ringer lets a blow slip every so often."""
    pts = [size[0] / ppp, size[1] / ppp]
    party = []
    for bell, lean, slip in [(1, -0.03, 0), (4, 0.02, 0), (6, 0.04, 5)]:
        party += [e for e in taps(bell, lean, 60.0, size=pts, slip=slip) if e["t"] > 2.0]
    party.sort(key=lambda e: e["t"])
    return {"size": size, "ppp": ppp, "events": party}


def main() -> None:
    plan = party_plan([1032, 1376], 1) | {
        "_": "Three people round the table take the 2nd, 5th and 7th ropes from the band, each marked in its "
        "own colour, and ring them through the plain hunt, each a little early or late in their own way (the "
        "7th's slipping now and then, its petal torn); the band rings the other five. The bells stood, the "
        "touch is shown: the rose and each ringer's tally bigger, an arc of the garland gilded, gold falling, "
        "the best striker's card gilt.",
        "film": {"from": 26.0, "to": 44.0, "every": 0.041666667, "fingers": True},
        "seconds": 44,
        "fps": 24,
        "shots": [
            {"t": 9.0, "name": "three"},
            {"t": 16.3, "name": "hunting"},
            {"t": 39.2, "name": "stood"},
            {"t": 40.6, "name": "gilded"},
        ],
        "audio": True,
    }
    (PLANS / "party.json").write_text(json.dumps(plan, indent=1) + "\n")
    # the same three on a phone, where the rose is a larger share of the screen and the cards' room is least
    phone = party_plan([1179, 2556], 3)
    plan = {
        "_": "The party on a phone: the rose, the swaps, every ringer's card on the screen and off the petals, "
        "and the touch shown big. Its taps are the party's own, checked there, so they are inert here.",
        "size": phone["size"],
        "ppp": phone["ppp"],
        "seconds": 41,
        "fps": 24,
        "events": [e | {"inert": True} for e in phone["events"]],
        "shots": [
            {"t": 9.0, "name": "three"},
            {"t": 16.3, "name": "hunting"},
            {"t": 40.6, "name": "gilded"},
        ],
    }
    (PLANS / "phone.json").write_text(json.dumps(plan, indent=1) + "\n")
    # the same three, careless: a quarter second out, one early, one late, one dropping blows
    lost = []
    for bell, lean, every in [(1, -0.26, 1), (4, 0.22, 1), (6, -0.3, 2)]:
        lost += [
            e for e in taps(bell, lean, 60.0, every=every, size=[1032, 1376]) if e["t"] > 2.0
        ]
    lost.sort(key=lambda e: e["t"])
    plan = {
        "_": "The same three ring carelessly, a quarter second out and dropping blows: their petals torn and "
        "turned grey, and at the stand the touch is lost: every rope jerks, the garland goes to soot, the "
        "petals come off and fall, and the bells are rung down muffled under the bassoon's low line; the empty, "
        "sooty rose stands a while before the band starts again.",
        "size": [1032, 1376],
        "ppp": 1,
        "film": {"from": 30.0, "to": 48.0, "every": 0.041666667, "fingers": True},
        "seconds": 48,
        "fps": 24,
        "events": lost,
        "shots": [
            {"t": 16.3, "name": "careless"},
            {"t": 39.6, "name": "fired-out"},
            {"t": 40.8, "name": "lost"},
            {"t": 44.5, "name": "emptied"},
        ],
        "audio": True,
    }
    (PLANS / "lost.json").write_text(json.dumps(plan, indent=1) + "\n")
    # one person on the treble, then letting go (the band takes it back)
    alone = [e for e in taps(0, 0.0, 14.0) if e["t"] > 1.0]
    plan = {
        "_": "One person takes the treble and rings it for a few rows, then lets go: after two blows dropped, "
        "the band's ringer takes it back.",
        "size": [1179, 2556],
        "ppp": 3,
        "seconds": 22,
        "fps": 24,
        "events": alone,
        "shots": [
            {"t": 4.0, "name": "taken"},
            {"t": 9.9, "name": "ringing"},
            {"t": 20.0, "name": "given-back"},
        ],
        "audio": True,
    }
    (PLANS / "alone.json").write_text(json.dumps(plan, indent=1) + "\n")


if __name__ == "__main__":
    main()
