"""Writes Beigoma's gesture plans (toys/beigoma/plans/): a finger circling to wind the cord, then a flick
toward the canvas, as raw down/move/up events (a plan's drag can't circle). The hands' places follow
`hands.rs` (`Place::of`) and `table.rs` (`Table::lay`) for the plan's screen, so the circles are drawn
round each player's own hand.

python3 tools/toys/beigoma/plans.py

The ending plan restores a match one round from its end: the save is made by the crate's `ending`
example (`cargo run --release -p beigoma --example ending`, run from toys/ with its target), and the
same example, given the plan, says who wins it (`... --example ending -- beigoma/plans/ending.json`).
"""

import json
import math
import os
import subprocess
from pathlib import Path

PLANS = Path(__file__).resolve().parents[3] / "toys" / "beigoma" / "plans"
PHONE = {"size": [1179, 2556], "ppp": 3}
IPAD = {"size": [2048, 2732], "ppp": 2}


def seats(n: int) -> list[tuple[str, list[float]]]:
    """The kit's Seats::facing on an upright screen: each seat's edge and its rect (fractions)."""
    if n == 2:
        return [("bottom", [0, 0.5, 1, 0.5]), ("top", [0, 0, 1, 0.5])]
    return [
        ("bottom", [0, 0.75, 1, 0.25]),
        ("right", [0.5, 0.25, 0.5, 0.5]),
        ("top", [0, 0, 1, 0.25]),
        ("left", [0, 0.25, 0.5, 0.5]),
    ]


UP = {"bottom": (0, -1), "top": (0, 1), "right": (-1, 0), "left": (1, 0)}


def place(w: float, h: float, n: int, s: int) -> tuple[tuple[float, float], tuple[float, float]]:
    """Seat `s`'s hand (points) and its way in, as hands.rs lays them."""
    edge, (fx, fy, fw, fh) = seats(n)[s]
    x, y, rw, rh = fx * w, fy * h, fw * w, fh * h
    up = UP[edge]
    right = (-up[1], up[0])
    across = rw if edge in ("bottom", "top") else rh
    mid = {
        "bottom": (x + rw / 2, y + rh),
        "top": (x + rw / 2, y),
        "left": (x, y + rh / 2),
        "right": (x + rw, y + rh / 2),
    }[edge]
    c = (w / 2, h / 2)
    short, long = min(w, h), max(w, h)
    rim = min(short * 0.47, long * 0.26) if n <= 2 else short * 0.31
    reach = (c[0] - mid[0]) * up[0] + (c[1] - mid[1]) * up[1]
    gap = max(reach - rim, 30.0)
    side = min(across * 0.2, 80.0)
    hand = (mid[0] + up[0] * gap * 0.45 + right[0] * side, mid[1] + up[1] * gap * 0.45 + right[1] * side)
    return hand, up


def wind_and_flick(t0: float, hand, up, fid: int, turns: float, way: int = 1, speed: float = 1500.0,
                   aim: float = 0.0, radius: float = 34.0) -> list[dict]:
    """A finger down beside the hand, circling `turns` times (way 1 clockwise on the screen), then a
    flick inward at `speed` points a second, `aim` across (points a second to the player's right)."""
    right = (-up[1], up[0])
    cx, cy = hand[0] - right[0] * 60 - up[0] * 10, hand[1] - right[1] * 60 - up[1] * 10
    ev: list[dict] = []
    steps = int(turns * 24)
    t = t0
    pts = []
    for k in range(steps + 1):
        a = way * k / 24 * 2 * math.pi
        pts.append((cx + radius * math.cos(a), cy + radius * math.sin(a)))
    ev.append({"t": round(t, 3), "down": [round(pts[0][0], 1), round(pts[0][1], 1)], "id": fid})
    for p in pts[1:]:
        t += 0.025
        ev.append({"t": round(t, 3), "move": [round(p[0], 1), round(p[1], 1)], "id": fid})
    # the flick: a quick straight stroke toward the canvas
    x, y = pts[-1]
    for k in range(1, 7):
        t += 1 / 60
        x += (up[0] * speed + right[0] * aim) / 60
        y += (up[1] * speed + right[1] * aim) / 60
        ev.append({"t": round(t, 3), "move": [round(x, 1), round(y, 1)], "id": fid})
    ev.append({"t": round(t + 0.005, 3), "up": [round(x, 1), round(y, 1)], "id": fid})
    return ev


def write(name: str, plan: dict) -> None:
    (PLANS / f"{name}.json").write_text(json.dumps(plan, ensure_ascii=False) + "\n")


def main() -> None:
    w, h = 393.0, 852.0
    h0, up0 = place(w, h, 2, 0)
    h1, up1 = place(w, h, 2, 1)
    play = wind_and_flick(1.0, h0, up0, 11, 3.0)
    write("play", {
        "_": "One player against the toy: a touch starts the match and the call (chit-chi-no-chi); the "
             "finger circles three times by its hand, winding the cord on, and flicks; the top flies on the "
             "call's last word with the toy's, they land, slide into the sag and fight.",
        **PHONE, "seconds": 14, "fps": 30, "strict_taps": True,
        "events": [{"t": 0.5, "tap": [w / 2, h - 60]}] + play,
        "shots": [0.4, 2.2, 3.4, 3.7, 4.4, 6.0, 9.0, 13.5],
        "film": {"from": 0, "to": 14, "every": 0.0625, "fingers": True}, "audio": True,
    })
    two = wind_and_flick(1.0, h0, up0, 21, 2.0) + wind_and_flick(1.1, h1, up1, 22, 4.0, way=-1, speed=1300, aim=200)
    write("two", {
        "_": "Two people facing across the phone: each winds by their own hand (the far one the other way "
             "round, so its top spins the other way) and flicks; the tops go in together on the call.",
        **PHONE, "seconds": 12, "fps": 30, "strict_taps": True,
        "events": [{"t": 0.5, "tap": [w / 2, h - 60]}] + sorted(two, key=lambda e: e["t"]),
        "shots": [2.0, 3.3, 3.6, 5.0, 8.0, 11.5], "audio": True,
    })
    hard = wind_and_flick(1.0, h0, up0, 31, 1.0, speed=3200)
    write("hard", {
        "_": "Thrown too hard: the top flies over the canvas and off the far side onto the stones; the toy's "
             "top wins the round, and played for keeps takes it into its heap.",
        **PHONE, "seconds": 9, "fps": 30, "strict_taps": True,
        "events": [{"t": 0.5, "tap": [w / 2, h - 60]}] + hard,
        "shots": [3.2, 3.5, 4.5, 6.5, 8.5], "audio": True,
    })
    write("strength", {
        "_": "Before a match, a tap on the toy's hand changes how it plays: a bigger hand and a lower top each "
             "time (the tall takao, the chudaka, the filed-down pecha), and round again.",
        **PHONE, "seconds": 5, "fps": 30, "strict_taps": True,
        "events": [{"t": 1.0, "tap": "hand 1"}, {"t": 2.5, "tap": "hand 1"}],
        "shots": [0.9, 1.4, 2.9, 4.5], "audio": True,
    })
    toys = PLANS.parents[1]
    run = ["cargo", "run", "--release", "-q", "-p", "beigoma", "--example", "ending"]
    save = subprocess.run(run, cwd=toys, capture_output=True, text=True, check=True, env=os.environ).stdout.strip()
    # the countdown starts after the point's pause (3 s), the call's last word 3 s later: wound and
    # flicked before it, the top goes in on the word
    last = wind_and_flick(3.2, h0, up0, 51, 3.0, speed=float(os.environ.get("ENDING_SPEED", "1300")),
                          aim=float(os.environ.get("ENDING_AIM", "-300")))
    write("ending", {
        "_": "A match one round from its end (restored from its throws): the near player winds and throws on "
             "the call, the toy's top is knocked out, and the match won, the winner's side stays lit, their own "
             "top held up, paper thrown over the tub and every top they took raised on the bare canvas; "
             "the loser's hand drawn back empty into their lap, its mat dark, and the band's fanfare.",
        **PHONE, "seconds": 13, "fps": 30, "strict_taps": True, "restore": save,
        "events": last,
        "shots": [{"t": 2.0, "name": "before"}, {"t": 5.0, "name": "wound"}, {"t": 5.4, "name": "fight"},
                  {"t": 6.5, "name": "won"}, {"t": 7.6, "name": "keep"}, {"t": 12.5, "name": "end"}],
        "film": {"from": 3, "to": 13, "every": 0.0625},
        "audio": True,
    })
    ih0, iup0 = place(1024, 1366, 4, 0)
    four = wind_and_flick(1.0, ih0, iup0, 41, 3.0)
    write("four", {
        "_": "Four round an iPad laid flat: a touch takes the near seat, the toy plays the other three; all four "
             "tops go in on the call.",
        **IPAD, "seconds": 12, "fps": 30, "strict_taps": True,
        "events": [{"t": 0.5, "tap": [512, 1300]}] + four,
        "shots": [2.0, 3.5, 5.0, 8.0, 11.5], "audio": True,
    })


if __name__ == "__main__":
    main()
