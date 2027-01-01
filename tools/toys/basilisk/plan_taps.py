#!/usr/bin/env python3
"""Writes Basilisk's scripted plans (toys/basilisk/plans/start.json, switches.json): a run of taps, left and
right in turn, timed as a good player would time them against the pocket's closing (run.rs `closes`),
a few full but not sweet, with a step left too late, a stumble and the end where the finger stops, so the plan shows hits and misses.

    python3 tools/toys/basilisk/plan_taps.py
"""

import json
from pathlib import Path

PLANS = Path(__file__).resolve().parents[3] / 'toys' / 'basilisk' / 'plans'
STEP = 0.09


def closes(x: float) -> float:
    u = min(max(x / 10.0, 0.0), 1.0)
    return 0.62 - 0.4 * u


def taps(start: float, steps: int, late: set[int], twice: set[int], slow: frozenset[int] = frozenset()) -> list[dict]:
    out, t, x, foot = [], start, 0.0, 0
    for i in range(steps):
        out.append({'t': round(t, 3), 'tap': 'left' if foot == 0 else 'right'})
        c = closes(x)
        if i in twice:
            # the same foot again, soon: a stumble
            out.append({'t': round(t + 0.6 * c, 3), 'tap': 'left' if foot == 0 else 'right'})
            t += 0.6 * c
        x += STEP
        gap = c * (1.18 if i in late else 0.9 if i in slow else 0.64)
        t += gap
        foot = 1 - foot
    return out


def main() -> None:
    # the first go: then the finger stops, it sinks, and a tap after starts the next from the bank
    first = taps(5.0, 56, {18}, {38}, frozenset({8, 26}))
    start = {
        '_': 'Left alone the lizard runs by itself; then a finger plays a go: left and right in turn, in time, one step left too late (the pocket closes on the foot: a glug), a stumble on the same foot twice, and the finger stops: it sinks and swims, the camera eases back and the red flag drops in on the strip above; a tap starts the next go from the bank.',
        'size': [1179, 2556], 'ppp': 3, 'seconds': 34, 'fps': 24,
        'events': first + taps(first[-1]['t'] + 4.0, 13, set(), set()),
        'film': {'from': 0.0, 'to': 34.0, 'every': 0.041666667, 'fingers': True},
        'shots': [2.0, 6.0, 9.0, 13.0, 18.0, 22.0, 25.5, 31.5], 'audio': True,
    }
    (PLANS / 'start.json').write_text(json.dumps(start) + '\n')
    switches = {
        '_': 'The rules\' switches: with the stroke switched off each foot only slaps, and the same good rhythm that crossed the creek sinks it within a few metres.',
        'size': [1170, 2532], 'ppp': 3, 'seconds': 14, 'fps': 20,
        'events': [{'t': 1.5, 'tap': 'switches'}, {'t': 1.8, 'switch': [0, False]}, {'t': 2.6, 'tap': [195, 250], 'inert': True}]
        + taps(3.5, 7, set(), set()),
        'shots': [{'t': 1.7, 'name': 'open'}, {'t': 4.5, 'name': 'slaps'}, {'t': 7.0, 'name': 'sinking'}, {'t': 11.0, 'name': 'under'}],
        'audio': True,
    }
    (PLANS / 'switches.json').write_text(json.dumps(switches) + '\n')


if __name__ == '__main__':
    main()
