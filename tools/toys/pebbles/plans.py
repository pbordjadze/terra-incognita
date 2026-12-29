"""Writes Pebbles' finger plans (`toys/pebbles/plans/party.json` and `alone.json`) from a few lines of
play per player, so the drags land on the nests where the toy lays them out.

    python3 tools/toys/pebbles/plans.py

The nests (pt, on a 393 x 852 pt phone): the toy puts each 10 stones' sizes in from its seat's edge
(a stone's size is the screen's short side / 35), at the middle of the seat (toy_kit::seats' four seats:
bottom, right, top and left). Change NEST_IN here if `colony.rs` changes it.
"""

import json
from pathlib import Path

W, H = 393.0, 852.0
U = min(W, H) / 35.0
NEST_IN = 10.0 * U
NESTS = {
    "bottom": (W / 2, H - NEST_IN),
    "right": (W - NEST_IN, H / 2),
    "top": (W / 2, NEST_IN),
    "left": (NEST_IN, H / 2),
}
OUT = Path(__file__).resolve().parents[3] / "toys" / "pebbles" / "plans"


class Plan:
    def __init__(self) -> None:
        self.events: list[dict] = []

    def tap(self, t: float, p: tuple[float, float], fid: int, hold: float = 0.25) -> None:
        self.events.append({"t": round(t, 3), "down": [round(p[0], 1), round(p[1], 1)], "id": fid})
        self.events.append({"t": round(t + hold, 3), "up": [round(p[0], 1), round(p[1], 1)], "id": fid})

    def drag(
        self, t: float, a: tuple[float, float], b: tuple[float, float], fid: int, secs: float = 0.4
    ) -> None:
        n = 8
        self.events.append({"t": round(t, 3), "down": [round(a[0], 1), round(a[1], 1)], "id": fid})
        for k in range(1, n + 1):
            f = k / n
            p = (a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f)
            self.events.append({"t": round(t + secs * f, 3), "move": [round(p[0], 1), round(p[1], 1)], "id": fid})
        self.events.append({"t": round(t + secs + 0.02, 3), "up": [round(b[0], 1), round(b[1], 1)], "id": fid})

    def sorted(self) -> list[dict]:
        return sorted(self.events, key=lambda e: e["t"])


def toward(a: tuple[float, float], b: tuple[float, float], k: float) -> tuple[float, float]:
    return (a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k)


def party() -> dict:
    """Three players (bottom, left, right) for a round and into the next: out for stones, raids on each
    other, the left one guarding, through the melt to the dry nest's iris and its first mark of a round
    won, then playing on in the second round with that mark still lit at its edge."""
    p = Plan()
    mid = (W / 2, H / 2)
    b, l, r, top = NESTS["bottom"], NESTS["left"], NESTS["right"], NESTS["top"]
    p.tap(1.0, b, 1)  # the touch that starts the match
    # the other two take their edges at once, each a finger on their own nest
    p.tap(1.05, l, 2, hold=0.9)
    p.tap(1.1, r, 3, hold=0.9)
    # where the moraine's drifts tend to lie: the open table between the nests
    spots = [(W * x, H * y) for x, y in ((0.3, 0.33), (0.7, 0.35), (0.5, 0.42), (0.3, 0.62), (0.7, 0.6), (0.5, 0.7))]
    t = 2.6
    k = 0
    while t < 79.0:
        if 55.0 < t < 68.5:
            # the melt, the iris and the next deal: hands off
            t += 2.1
            k += 1
            continue
        # each player a drag every two seconds or so: to the moraine, now and then at a rival's nest
        p.drag(t, toward(b, mid, 0.3), spots[(k * 5 + 3) % 6] if k % 5 != 4 else toward(b, r, 0.95), 1)
        lt = t + 0.7
        if k % 5 == 2:
            # the left player holds their nest a while (their bird watches), then lets go
            p.tap(lt, l, 2, hold=2.0)
        else:
            p.drag(lt, toward(l, mid, 0.3), spots[(k * 7 + 1) % 6] if k % 5 != 4 else toward(l, top, 0.95), 2)
        rt = t + 1.4
        target = toward(r, l, 0.92) if k % 4 == 1 else spots[(k * 3 + 2) % 6]
        p.drag(rt, toward(r, mid, 0.3), target, 3)
        t += 2.1 + 0.3 * (k % 2)
        k += 1
    return {
        "_": "Three players round the phone (bottom, left and right; the top nest is the colony's): one touch "
        "starts the match, each sends their bird out for stones or at a rival's nest, the left one holds "
        "theirs to guard it and the right one's raids on it are beaten back; then the melt, the iris on the "
        "dry nest and its first mark of a round won laid in white at its edge, and on into the second round.",
        "size": [1179, 2556],
        "ppp": 3,
        "seconds": 80,
        "fps": 24,
        "events": p.sorted(),
        "film": {"from": 0.0, "to": 30.0, "every": 0.041666667, "fingers": True},
        "shots": [
            {"t": 2.2, "name": "dealt"},
            {"t": 1.17, "name": "three"},
            {"t": 7.4, "name": "fight"},
            {"t": 36.2, "name": "fight2"},
            {"t": 30.0, "name": "mounds"},
            {"t": 38.5, "name": "coming"},
            {"t": 50.0, "name": "melt"},
            {"t": 60.5, "name": "dry"},
            {"t": 62.5, "name": "won"},
            {"t": 77.0, "name": "later"},
        ],
        "audio": True,
    }


def alone() -> dict:
    """One person on the bottom edge: out twice for stones, holds the nest while the colony raids it, then
    raids the right-hand nest."""
    p = Plan()
    b, r = NESTS["bottom"], NESTS["right"]
    mid = (W / 2, H / 2)
    p.drag(1.0, toward(b, mid, 0.3), toward(b, mid, 0.8), 1)
    p.drag(3.5, toward(b, mid, 0.3), (W * 0.3, H * 0.55), 1)
    p.tap(6.0, b, 1, hold=4.5)
    p.drag(11.5, toward(b, mid, 0.3), toward(b, r, 0.95), 1, secs=0.6)
    return {
        "_": "One person alone: they take the bottom edge and send their bird out twice for stones, hold their "
        "nest while the colony's birds come to raid it, then send their own bird to raid the right-hand nest.",
        "size": [1179, 2556],
        "ppp": 3,
        "seconds": 18,
        "fps": 24,
        "events": p.sorted(),
        "film": {"from": 0.0, "to": 18.0, "every": 0.041666667, "fingers": True},
        "shots": [{"t": 2.0, "name": "out"}, {"t": 8.0, "name": "guard"}, {"t": 14.0, "name": "raid"}],
        "audio": True,
    }


def main() -> None:
    for name, plan in (("party", party()), ("alone", alone())):
        (OUT / f"{name}.json").write_text(json.dumps(plan) + "\n")
        print(f"{name}: {len(plan['events'])} events")


if __name__ == "__main__":
    main()
