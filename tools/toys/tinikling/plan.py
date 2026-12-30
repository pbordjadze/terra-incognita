"""Writes Tinikling's filmed plans, their taps on the dance's own beats (toys/tinikling/src/dance.rs).

    python3 tools/toys/tinikling/plan.py            # writes toys/tinikling/plans/start.json
    python3 tools/toys/tinikling/plan.py --half OUT # the same plan at half size, for iterating

A touch at T starts a round: a bar of count-in from T + 0.25 at the opening tempo, then bar n at
START + STEP * n beats a minute, three beats a bar. A step is a tap on the left or right anchor.
"""

import json
import sys
from pathlib import Path

START, STEP, MAX = 92.0, 5.0, 236.0


def beats(t0, bars):
    """The beat times of a round touched at t0: [(t, bar, idx)] for bars 0..bars-1."""
    out = []
    t = t0 + 0.25 + 3 * 60.0 / START
    for n in range(bars):
        b = 60.0 / min(START + STEP * n, MAX)
        for i in range(3):
            out.append((t + i * b, n, i))
        t += 3 * b
    return out


def round_taps(t0, bars, offs):
    """Taps for a round touched at t0: the touch, then a step on each beat, `offs[(bar, idx)]` off it
    (None: no step)."""
    ev = [{"t": round(t0, 3), "tap": "left"}]
    foot = 0
    for t, n, i in beats(t0, bars):
        off = offs.get((n, i), 0.012)
        if off is None:
            continue
        ev.append({"t": round(t + off, 3), "tap": ["left", "right"][foot]})
        foot ^= 1
    return ev


def mash(t0, until, every=0.11):
    """A reader mashing the screen from the touch at t0 until `until`, alternating halves."""
    ev = [{"t": round(t0, 3), "tap": "left"}]
    t, foot = t0 + every, 1
    while t < until:
        ev.append({"t": round(t, 3), "tap": ["left", "right"][foot]})
        foot ^= 1
        t += every
    return ev


def start():
    # left alone 7 s (she dances by herself); then a round: eight clean bars, a rough step in bar 4,
    # then a step too late in bar 9, caught; then a round mashed, caught on its first clap (the best's
    # sign ahead in the dust); a fresh touch, and three clean bars more
    events = round_taps(7.0, 9, {(3, 1): 0.16, (8, 2): 0.2})
    caught = beats(7.0, 9)[-1][0] + 0.2
    second = caught + 2.0
    clap = beats(second, 1)[-1][0]
    events += mash(second, clap + 0.05)
    third = clap + 0.115 + 2.4
    events += round_taps(third, 3, {})
    end = third + 9.0
    return {
        "_": "Left alone the girl dances the tinikling by herself; then a reader's round: a step on every beat, one rough, tallies cut bar by bar, then a step too late and her ankle is caught; then a round mashed, caught on its first clap; a touch and the next round starts.",
        "size": [1179, 2556],
        "ppp": 3,
        "seconds": round(end, 2),
        "fps": 16,
        "events": events,
        "film": {"from": 0.0, "to": round(end, 2), "every": 0.0625},
        "shots": [
            round(beats(7.0, 9)[9][0] + 0.06, 2),
            round(caught + 0.25, 2),
            round(clap + 0.115 + 0.4, 2),
            round(third + 0.25 + 3 * 60 / START + 3 * 60 / START + 2.2, 2),
        ],
        "audio": True,
        "strict_taps": False,
    }


def main():
    plan = start()
    if len(sys.argv) > 2 and sys.argv[1] == "--half":
        plan["size"] = [590, 1278]
        plan["ppp"] = 1.5
        Path(sys.argv[2]).write_text(json.dumps(plan))
        return
    here = Path(__file__).resolve().parents[3]
    (here / "toys/tinikling/plans/start.json").write_text(
        json.dumps(plan, indent=1) + "\n"
    )


if __name__ == "__main__":
    main()
