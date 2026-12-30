"""Makes Dragon Boats' room plans (`toys/dragonboats/plans/room.json`, `padsound.json`) from the drums' beats.

A plan can't hear the drum, so its phones' strokes are written at the beats the race's drums struck in the
last play of the plan. The drummers' pace answers the race (a boat behind pushes), so the beats move a
little as the strokes do: play, make, play again until the beats stop moving (two or three times).

    cd toys
    DRAGONBOATS_BEATS=1 cargo run --release -p dragonboats --bin dragonboats-check -- \\
        play dragonboats/plans/room.json build/dragonboats/beats 2> build/dragonboats/beats.log
    python3 ../tools/toys/dragonboats/room_plan.py build/dragonboats/beats.log

The phones: the first (red, the front bench) pulls in time all race; the second (green) pulls loosely, its
line drops for a few seconds, it puts the phone down for seven seconds and comes back in time; the third
(red) pulls wildly, two or three strokes a beat, then stops, and leaves: it stands on the bank. `padsound.json` is the first
phone played as the plan's own (its sound recorded) on a screen of its own with the same race: its audio
is mixed into the room's film as the phone in a player's hand.
"""

from __future__ import annotations

import json
import random
import sys
from pathlib import Path

PLANS = Path(__file__).resolve().parents[3] / "toys" / "dragonboats" / "plans"
SECONDS = 44.0
LAG = 0.04  # the pad's own bias for the room's sound (pad.rs)


def drag(t: float) -> dict:
    return {"t": round(t, 3), "drag": [[200, 520], [200, 860]], "for": 0.28}


def beats_of(log: Path) -> dict[int, list[float]]:
    beats: dict[int, list[float]] = {0: [], 1: []}
    for line in log.read_text().splitlines():
        parts = line.split()
        if len(parts) == 3 and parts[0] == "beat":
            beats[int(parts[1])].append(float(parts[2]))
    return {b: sorted(set(v)) for b, v in beats.items()}


def strokes(beats: list[float], spread: float, keep, rng: random.Random) -> list[dict]:
    out = []
    for b in beats:
        if keep(b):
            out.append(drag(b + LAG + rng.gauss(0.0, spread)))
    return out


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    beats = beats_of(Path(sys.argv[1]))
    rng = random.Random(7)
    one = [{"t": 2.5, "together": "join"}] + strokes(
        beats[0], 0.02, lambda b: b > 5.0, rng
    )
    two = (
        [{"t": 2.59, "together": "join"}]
        + strokes(beats[1], 0.09, lambda b: 5.0 < b < 20.0 or b > 27.0, rng)
        + [{"t": 12.0, "together": "drop"}]
    )
    wild = []
    t = 5.4
    while t < 10.0:
        wild.append(drag(t))
        t += 0.3 + 0.12 * rng.random()
    three = [{"t": 2.8, "together": "join"}] + wild + [{"t": 16.0, "together": "leave"}]
    film = {"from": 0.0, "to": SECONDS, "every": 0.0666667}
    pads = [
        {
            "_": "Red's front bench: in time all race.",
            "events": one,
            "shots": [{"t": 12.0, "name": "pulling"}, {"t": 41.0, "name": "won"}],
            "film": film,
        },
        {
            "_": "Green's front bench: loosely; its line drops at 12 s; the phone put down from 20 to 27 s.",
            "events": sorted(two, key=lambda e: e["t"]),
            "shots": [{"t": 13.0, "name": "lost"}, {"t": 24.0, "name": "idle"}],
            "film": film,
        },
        {
            "_": "Red's second bench: wildly, two or three strokes a beat; then still; then it leaves at 16 s and stands on the bank (never the solo race).",
            "events": three,
            "shots": [{"t": 8.0, "name": "wild"}],
            "film": film,
        },
    ]
    room = {
        "_": "Round one big screen: the screen (a TV) starts a room; three phones join as benches (each "
        "phone's part says how it pulls). Made by tools/toys/dragonboats/room_plan.py from the drums' beats.",
        "size": [1920, 1080],
        "ppp": 1.5,
        "seconds": SECONDS,
        "fps": 30,
        "events": [{"t": 0.5, "together": "start"}],
        "shots": [
            {"t": 4.0, "name": "line"},
            {"t": 20.0, "name": "racing"},
            {"t": 32.0, "name": "late"},
            {"t": 40.0, "name": "won"},
        ],
        "film": film,
        "audio": True,
        "pads": pads,
    }
    (PLANS / "room.json").write_text(json.dumps(room, indent=1) + "\n")
    sound = {
        "_": "The room's first phone (red's front bench) played as this plan's own, so its sound is recorded: "
        "a screen of its own starts the room and the phone joins it. Mixed into the room's film. Made by "
        "tools/toys/dragonboats/room_plan.py.",
        "size": [1179, 2556],
        "ppp": 3,
        "seconds": SECONDS,
        "fps": 10,
        "events": one,
        "shots": [{"t": 12.0, "name": "pulling"}],
        "audio": True,
        "pads": [
            {
                "_": "The screen.",
                "size": [1920, 1080],
                "ppp": 1.5,
                "events": [{"t": 0.5, "together": "start"}],
                "shots": [],
            },
            {"_": "Green's phone, as in the room.", "events": pads[1]["events"], "shots": []},
            {"_": "Red's wild phone, as in the room.", "events": three, "shots": []},
        ],
    }
    (PLANS / "padsound.json").write_text(json.dumps(sound, indent=1) + "\n")
    print(f"red {len(beats[0])} beats, green {len(beats[1])}; wrote room.json and padsound.json")


if __name__ == "__main__":
    main()
