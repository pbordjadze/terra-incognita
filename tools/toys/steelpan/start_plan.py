#!/usr/bin/env python3
"""Writes Steelpan's start plan (the film a critic sees): the toy playing itself, then a player's touches, each
at a point so the film draws a finger mark where it lands: a random beginner's taps (seeded), a held roll, a
strum across the outer circle, then the iron for a Panorama round with drops struck on time, one let go by and
one struck late (a miss and a slip). Places are worked out from the toy's geometry (lib.rs `place`, pan.rs
`notes`); the tune and tempo are read from music.rs.

    python3 tools/toys/steelpan/start_plan.py toys/steelpan/plans/start.json
"""
import json
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from round_plan import tune  # the tune's reader lives beside it

W, H, PPP = 1179, 2556, 3
FIFTHS = [0, 7, 2, 9, 4, 11, 6, 1, 8, 3, 10, 5]
NAMES = ['C', 'C#', 'D', 'Eb', 'E', 'F', 'F#', 'G', 'G#', 'A', 'Bb', 'B']


def place() -> tuple[list[float], float, list[float]]:
    """The pan's centre and radius and the iron's centre, in pixels (portrait)."""
    r = min(0.465 * W, 0.3 * H)
    c = [0.5 * W, 0.43 * H]
    ir = 0.12 * W
    iron = [0.3 * W, min(c[1] + r + 0.5 * (H - c[1] - r), H - ir * 1.6)]
    return c, r, iron


def dents() -> dict[str, list[float]]:
    """Each note's name and its centre in points."""
    c, r, _ = place()
    out = {}
    for i in range(29):
        if i < 12:
            ring, slot, midi = 0, i, 60 + FIFTHS[i]
        elif i < 24:
            ring, slot, midi = 1, i - 12, 72 + FIFTHS[i - 12]
        else:
            ring, slot, midi = 2, [0, 7, 2, 9, 4][i - 24], 84 + (i - 24)
        a = -math.pi / 2 + 2 * math.pi * slot / 12
        rad = [0.745, 0.445, 0.19][ring]
        name = f'{NAMES[midi % 12]}{midi // 12 - 1}'
        out[name] = [round((c[0] + rad * r * math.cos(a)) / PPP, 1), round((c[1] + rad * r * math.sin(a)) / PPP, 1)]
    return out


def main() -> None:
    out = Path(sys.argv[1])
    d = dents()
    c, r, iron = place()
    events: list[dict] = []
    # a beginner: taps anywhere on and around the pan, unevenly
    rng = random.Random(7)
    t = 7.0
    for _ in range(9):
        a = rng.uniform(0, 2 * math.pi)
        rad = math.sqrt(rng.uniform(0, 1)) * 1.08 * r
        events.append({'t': round(t, 3), 'tap': [round((c[0] + rad * math.cos(a)) / PPP, 1), round((c[1] + rad * math.sin(a)) / PPP, 1)]})
        t += rng.uniform(0.25, 0.6)
    events.append({'t': 11.0, 'hold': d['E5'], 'for': 1.3})
    events.append({'t': 12.8, 'drag': [d['C4'], d['A4']], 'for': 0.8})
    # the iron, then the round's first drops: on time, a little late, let go by, struck late, on time
    tap = 14.6
    events.append({'t': tap, 'tap': [round(iron[0] / PPP, 1), round(iron[1] / PPP, 1)]})
    bpm, notes = tune()
    beat = 60 / bpm
    start = tap + 0.05 + 4 * beat
    strong = [n for n in notes if n[3]]
    offsets = [0.0, 0.04, None, 0.32, -0.03, 0.02]
    for (bar, step, midi, _), off in zip(strong, offsets):
        if off is None:
            continue
        at = start + bar * 4 * beat + step * beat / 4 + off
        events.append({'t': round(at, 3), 'tap': d[f'{NAMES[midi % 12]}{midi // 12 - 1}']})
    seconds = 23.5
    plan = {
        '_': 'The film: left alone the toy plays its calypso (paint already on the whole face, drying); then a player: a random beginner\'s taps, a held roll, a strum across the outer circle, the iron for a Panorama round, its drops struck on time, one let go by (it drips grey) and one struck late (a clank in the groove). Written by tools/toys/steelpan/start_plan.py.',
        'size': [W, H], 'ppp': PPP, 'seconds': seconds, 'fps': 24, 'events': events,
        'film': {'from': 0.0, 'to': seconds, 'every': 1 / 24, 'fingers': False},
        'shots': [{'t': 3.0, 'name': 'alone'}, {'t': 9.1, 'name': 'beginner'}, {'t': 11.9, 'name': 'roll'}, {'t': 19.5, 'name': 'round'}],
        'audio': True,
    }
    out.write_text(json.dumps(plan, indent=1) + '\n')
    print(f'{out}: {len(events)} touches, the round from {start:.2f} s')


if __name__ == '__main__':
    main()
