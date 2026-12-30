#!/usr/bin/env python3
"""Writes Foucault's Pendulum's pass-the-phone plan (toys/pendulum/plans/turn.json): a first player turns the
phone a little at each swing, in its rhythm, bringing the next standing peg under the bob as it comes (the
turns are worked out by `toys/pendulum/src/aimed.rs`, which plays the swing as the toy and the check do);
then, the ring standing again, a second player spins the phone flat out, for comparison.

    cd toys && CARGO_TARGET_DIR=... cargo test --release -p pendulum --lib aimed -- --nocapture > /tmp/aimed.txt
    python3 tools/toys/pendulum/plans.py /tmp/aimed.txt [spins]
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    line = next(x for x in Path(sys.argv[1]).read_text().splitlines() if x.startswith("AIMED "))
    _, t, swings, rest = line.split(" ", 3)
    events: list = [{"t": 0.5, "heading": 200}] + json.loads(rest)
    t = float(t)
    h = events[-1]["heading"]
    # the ring lies, stands again; the next player spins it as fast as a hand goes, on and on
    t0 = round(t + 5.0, 2)
    spins = int(sys.argv[2]) if len(sys.argv) > 2 else 40
    scale = float(sys.argv[3]) if len(sys.argv) > 3 else 1.0
    speeds = [34.0, 47.0, 29.0, 52.0, 38.0, 44.0, 31.0]
    for i in range(spins):
        h = (h - scale * speeds[i % len(speeds)]) % 360
        events.append({"t": round(t0 + i * 1.0, 3), "heading": round(h, 2), "for": 1.0})
    seconds = round(t0 + spins + 3.0)
    plan = {
        "_": "Pass the phone: a first player turns the phone a little at each swing, in its rhythm, bringing the next "
        f"standing peg under the bob as it comes (misses: {swings}; written by tools/toys/pendulum/plans.py); their "
        "plate lifts into the first place. The ring stands again and the second player spins the phone flat out: "
        "the bob comes down between pegs and on fallen ones, a miss scratched under its plate each time.",
        "size": [1179, 2556], "ppp": 3, "seconds": seconds, "fps": 24, "events": events,
        "shots": [{"t": 1.0, "name": "held"}, {"t": 12.0, "name": "aiming"}, {"t": round(t + 1.0, 1), "name": "lifting"},
                  {"t": round(t + 3.0, 1), "name": "marked"},
                  {"t": round(t0 + 15, 1), "name": "spinning"}, {"t": seconds - 0.5, "name": "two"}],
        "film": {"from": 0.0, "to": seconds, "every": 0.041666667}, "audio": True,
    }
    out = ROOT / "toys/pendulum/plans/turn.json"
    out.write_text(json.dumps(plan) + "\n")
    print(out, seconds, "s")


if __name__ == "__main__":
    main()
