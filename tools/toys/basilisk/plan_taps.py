#!/usr/bin/env python3
"""Writes Basilisk's scripted plans (toys/basilisk/plans/start.json): a run of taps, left and
right in turn, timed as a good player would time them against the pocket's closing (run.rs `closes`), with
a step left too late, a stumble and the end where the finger stops, so the plan shows hits and misses.

    python3 tools/toys/basilisk/plan_taps.py
"""

import json
from pathlib import Path

PLANS = Path(__file__).resolve().parents[3] / 'toys' / 'basilisk' / 'plans'
STEP = 0.09


def closes(x: float) -> float:
    u = min(max(x / 10.0, 0.0), 1.0)
    return 0.5 - 0.28 * u


def taps(start: float, steps: int, late: set[int], twice: set[int]) -> list[dict]:
    out, t, x, foot = [], start, 0.0, 0
    for i in range(steps):
        out.append({'t': round(t, 3), 'tap': 'left' if foot == 0 else 'right'})
        c = closes(x)
        if i in twice:
            # the same foot again, soon: a stumble
            out.append({'t': round(t + 0.6 * c, 3), 'tap': 'left' if foot == 0 else 'right'})
            t += 0.6 * c
        x += STEP
        gap = c * (1.18 if i in late else 0.64)
        t += gap
        foot = 1 - foot
    return out


def main() -> None:
    start = {
        '_': 'Left alone the lizard runs by itself; then a finger plays a go: left and right in turn, in time, one step left too late (the pocket closes on the foot: a glug), a stumble on the same foot twice, and the finger stops: it sinks and swims, and the camera pulls back over the run and the flag.',
        'size': [1179, 2556], 'ppp': 3, 'seconds': 30, 'fps': 24,
        'events': taps(5.0, 70, {22}, {45}),
        'film': {'from': 0.0, 'to': 30.0, 'every': 0.041666667, 'fingers': True},
        'shots': [2.0, 6.0, 9.0, 13.0, 18.0, 23.0, 27.0], 'audio': True,
    }
    (PLANS / 'start.json').write_text(json.dumps(start) + '\n')


if __name__ == '__main__':
    main()
