"""Writes Mint Tea's pass-the-phone plan (toys/mintea/plans/pass.json): four players, one by the phone's tilt
and three by touch, a good pour, a low one, one too high that breaks into beads, and one left untouched.

    python3 tools/toys/mintea/plans.py

The finger's height above the glass's rim is laid out as `scene::Layout::of` lays it for the plan's size
(590 x 1278 px at 1.5 px a point): keep the two in step if the layout moves.
"""

import json
import math
from pathlib import Path

W, H, PPP = 590, 1278, 1.5
RIM = H * 0.775
MOUTH_X = W * 0.6
S = max(min((RIM - H * 0.02) / 72.0, MOUTH_X / 25.0), 0.5)
LEVEL = [0.0, -0.8, -0.6]


def y_at(height_cm: float) -> float:
    """The finger's y (points) that holds the spout `height_cm` above the rim."""
    return (RIM - height_cm * S) / PPP


def held(lean: float, lift: float) -> list[float]:
    """The gravity of a phone leaned `lean` (sine) right and stood `lift` radians up from LEVEL."""
    pitch = math.atan2(0.6, 0.8) - lift
    rest = math.sqrt(1.0 - lean * lean)
    return [round(lean, 3), round(-math.cos(pitch) * rest, 3), round(-math.sin(pitch) * rest, 3)]


def drag(fid: int, t0: float, secs: float, height: float, right: float = 0.0, rise: float = 0.8) -> list[dict]:
    """A finger held on the table, drawn up to `height` cm over `rise` s, held, and let go."""
    x0, y0 = 200.0, y_at(6.0)
    ev: list[dict] = [{"t": t0, "down": [x0, round(y0, 1)], "id": fid}]
    n = 8
    for i in range(1, n + 1):
        u = i / n
        ev.append({"t": round(t0 + rise * u, 3), "move": [round(x0 + right * u, 1), round(y0 + (y_at(height) - y0) * u, 1)], "id": fid})
    end = [round(x0 + right, 1), round(y_at(height), 1)]
    k = t0 + rise
    while k + 0.3 < t0 + secs:
        k += 0.3
        ev.append({"t": round(k, 3), "move": end, "id": fid})
    ev.append({"t": round(t0 + secs, 3), "up": end, "id": fid})
    return ev


def main() -> None:
    events: list[dict] = [{"t": 0.0, "gravity": LEVEL}]
    # the madder player by tilt: tipped right to pour, then stood up to lift the pot, then back
    events += [
        {"t": 1.0, "gravity": held(0.3, 0.0), "for": 0.4},
        {"t": 1.5, "gravity": held(0.3, 0.3), "for": 1.2},
        {"t": 5.0, "gravity": LEVEL, "for": 0.4},
    ]
    events += drag(2, 11.5, 4.5, 9.0)  # cobalt: from low
    events += drag(3, 22.5, 3.6, 58.0, right=-70.0, rise=0.5)  # mint: too high and thin, it beads
    # saffron's glass waits at its place under the pot, untouched: set out empty, it ends the round
    plan = {
        "_": "Passed between four players: madder tips and stands the phone up and pours from high; cobalt pours "
        "low by touch; mint drags far too high and the stream breaks into beads that spill on the tray; saffron "
        "never touches it: the glass waits at its place, the upright pot over it, then is set out empty and dry, the four "
        "glasses are lined up side by side, and the next round begins. Written by tools/toys/mintea/plans.py.",
        "audio": True,
        "size": [W, H],
        "ppp": PPP,
        "seconds": 46,
        "fps": 20,
        "events": events,
        "shots": [
            {"t": 7.2, "name": "served"},
            {"t": 17.5, "name": "low"},
            {"t": 25.0, "name": "beads"},
            {"t": 28.5, "name": "spilled"},
            {"t": 36.0, "name": "untouched"},
            {"t": 41.5, "name": "lineup"},
            {"t": 45.5, "name": "next"},
        ],
    }
    out = Path(__file__).resolve().parents[3] / "toys/mintea/plans/pass.json"
    out.write_text(json.dumps(plan, indent=1) + "\n")
    print(out)


if __name__ == "__main__":
    main()
