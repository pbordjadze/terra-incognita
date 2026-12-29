#!/usr/bin/env python3
"""Writes the kites toy's finger plans (toys/kites/plans/) that are too long to write by hand: two thumbs at
once, each in its own half, on an upright phone (393 x 852 points, the check's 1179 x 2556 at 3 px a point).

    python3 tools/toys/kites/plans.py

The toy flies a half's kite straight ahead of its thumb (toys/kites/src/lib.rs `aim_of`): across is across, and
the kite flies LEAD (0.16) of the whole depth further from the thumb's own edge than the thumb, between 0.24 and
0.76 of the way to the far roof. `kite_finger` is that map turned round.
"""
import json
import math
from pathlib import Path

W, H = 393.0, 852.0
LEAD = 0.16
PLANS = Path(__file__).resolve().parents[3] / 'toys' / 'kites' / 'plans'


# the phone on its side (the landscape plan): seat 0's edge is the right, seat 1's the left (toy-kit seats.rs)
LAND = {'on': False}


def kite_finger(seat: int, x: float, y: float) -> list[float]:
    """The screen point (points) of a finger in `seat` that flies its kite to its own local place (x across
    from its player's left, y from its edge, as fractions of the width and of the whole depth)."""
    local = [x * W, (y - LEAD) * H]
    if LAND['on']:
        if seat == 0:
            return [round(H - local[1], 1), round(W - local[0], 1)]
        return [round(local[1], 1), round(local[0], 1)]
    if seat == 0:
        return [round(local[0], 1), round(H - local[1], 1)]
    return [round(W - local[0], 1), round(local[1], 1)]


def hold(events: list, seat: int, fid: int, t0: float, t1: float, at: tuple[float, float]) -> None:
    p = kite_finger(seat, *at)
    events.append({'t': round(t0, 3), 'down': p, 'id': fid})
    events.append({'t': round(t1, 3), 'up': p, 'id': fid})


def saw(events: list, seat: int, fid: int, t0: float, t1: float, sweep: tuple[float, float], y: float, amp: float) -> None:
    """A thumb down at t0 that sweeps its kite across from sweep[0] to sweep[1] (1.2 s) at depth y, then saws:
    in and out along its depth, amp either side, until t1."""
    t = t0
    events.append({'t': round(t, 3), 'down': kite_finger(seat, sweep[0], y), 'id': fid})
    while t < t1:
        t += 1 / 30
        u = (t - t0) / 1.2
        if u < 1:
            x, yy = sweep[0] + (sweep[1] - sweep[0]) * u, y
        else:
            x = sweep[1]
            yy = y + amp * math.sin((t - t0 - 1.2) * 2 * math.pi / 0.9)
        events.append({'t': round(t, 3), 'move': kite_finger(seat, x, yy), 'id': fid})
    events.append({'t': round(t1 + 0.01, 3), 'up': kite_finger(seat, sweep[1], y), 'id': fid})


def saw_on(events: list, seat: int, fid: int, t0: float, t1: float, sweep: tuple[float, float], y: float,
           amp: float) -> None:
    """A thumb down from t0 to t1 that keeps its kite moving the whole time, round after round: across and back
    between sweep[0] and sweep[1] (a 4 s swing) while sawing in and out along its depth, amp either side."""
    t = t0
    events.append({'t': round(t, 3), 'down': kite_finger(seat, sweep[0], y), 'id': fid})
    while t < t1:
        t += 1 / 30
        swing = abs(((t - t0) / 4.0) % 2.0 - 1.0)
        x = sweep[1] + (sweep[0] - sweep[1]) * swing
        yy = y + amp * math.sin((t - t0) * 2 * math.pi / 0.9)
        events.append({'t': round(t, 3), 'move': kite_finger(seat, x, yy), 'id': fid})
    events.append({'t': round(t1 + 0.01, 3), 'up': kite_finger(seat, sweep[0], y), 'id': fid})


def write(name: str, note: str, seconds: float, events: list, shots: list, film: bool = True) -> None:
    size = [2556, 1179] if LAND['on'] else [1179, 2556]
    plan = {'_': note, 'size': size, 'ppp': 3, 'seconds': seconds, 'fps': 24,
            'events': sorted(events, key=lambda e: e['t'])}
    if film:
        plan['film'] = {'from': 0.0, 'to': seconds, 'every': 0.041666667, 'fingers': True}
    plan['shots'] = shots
    plan['audio'] = True
    (PLANS / f'{name}.json').write_text(json.dumps(plan) + '\n')


# the duel's stills: the count-in, the hook, each cut, the match won
SHOTS = [2.0, 7.0, 44.5, 45.4, 50.0]
LAND_SHOTS = [8.0, 14.0, 14.6]


def main() -> None:
    ev: list = []
    ev.append({'t': 0.8, 'tap': kite_finger(0, 0.5, 0.3)})
    # the count-in is three beats: play from 3.8 s
    hold(ev, 1, 2, 4.0, 51.0, (0.35, 0.45))
    saw_on(ev, 0, 1, 4.0, 51.0, (0.20, 0.62), 0.63, 0.03)
    write('duel', 'A whole match, two thumbs at once: a touch starts it and it counts in; the top player holds their '
          'kite still, the bottom one keeps theirs moving across the other line, sawing in and out, and each round '
          'the held line parts. The bottom roof takes three rounds and the match.', 52, ev,
          SHOTS)
    ev = [{'t': 0.8, 'tap': kite_finger(0, 0.5, 0.3)}]
    hold(ev, 0, 1, 4.0, 16.0, (0.45, 0.45))
    write('alone', 'One person alone holds their kite still in the sky; the top half flies itself, crosses the line and '
          'saws it through: holding still loses.', 17, ev, [0.5, 4.5, 7.0, 10.0, 13.0, 16.5])
    LAND['on'] = True
    ev = [{'t': 0.8, 'tap': kite_finger(0, 0.5, 0.3)}]
    hold(ev, 1, 2, 4.0, 20.0, (0.35, 0.45))
    saw_on(ev, 0, 1, 4.0, 20.0, (0.20, 0.62), 0.6, 0.03)
    write('landscape', 'The phone on its side, two thumbs: the right player keeps their kite moving across the other '
          'line, the left one holds still; the two kites keep apart, and the held line parts.', 20, ev,
          LAND_SHOTS)
    LAND['on'] = False


if __name__ == '__main__':
    main()
