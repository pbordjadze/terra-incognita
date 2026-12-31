#!/usr/bin/env python3
"""Writes a plan that plays a Panorama round of Steelpan as a player would: the iron tapped, then each of the
tune's notes struck on its dent (by name) at its time, `--late` seconds off, and `--skip` of every n notes left
unplayed (to see misses). The tune and tempo are read from toys/steelpan/src/music.rs.

    python3 tools/toys/steelpan/round_plan.py toys/steelpan/plans/round.json [--late 0.03] [--skip 4] [--film]
"""
import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
NAMES = ['C', 'C#', 'D', 'Eb', 'E', 'F', 'F#', 'G', 'G#', 'A', 'Bb', 'B']


def tune() -> tuple[float, list[tuple[int, int, int, bool]]]:
    src = (ROOT / 'toys' / 'steelpan' / 'src' / 'music.rs').read_text()
    m = re.search(r'pub const BPM: f64 = ([\d.]+);', src)
    assert m, 'no BPM in music.rs'
    bpm = float(m.group(1))
    body = src.split('pub const TUNE', 1)[1].split('];', 1)[0]
    notes = [(int(a), int(b), int(c), d == 'true') for a, b, c, d in re.findall(r'\((\d+), (\d+), (\d+), (true|false)\)', body)]
    return bpm, notes


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument('out')
    ap.add_argument('--late', type=float, default=0.0)
    ap.add_argument('--skip', type=int, default=0)
    ap.add_argument('--film', action='store_true')
    a = ap.parse_args()
    bpm, notes = tune()
    beat = 60.0 / bpm
    step = beat / 4
    tap = 1.0
    start = tap + 0.05 + 4 * beat
    events: list[dict] = [{'t': tap, 'tap': 'iron'}]
    k = 0
    for p in range(2):
        for bar, st, midi, strong in notes:
            if p == 0 and not strong:
                continue
            k += 1
            if a.skip and k % a.skip == 0:
                continue
            t = start + (p * 8 + bar) * 4 * beat + st * step + a.late
            events.append({'t': round(t, 4), 'tap': f'{NAMES[midi % 12]}{midi // 12 - 1}'})
    end = start + 17 * 4 * beat
    plan = {'_': 'A Panorama round played by a script: the iron tapped, then each of the tune\'s notes struck on its drop'
                 + (f', {a.late * 1000:.0f} ms late' if a.late else '') + (f', every {a.skip}th left' if a.skip else '') + '.',
            'size': [1179, 2556], 'ppp': 3, 'seconds': round(end + 4, 2), 'fps': 24, 'events': events,
            'shots': [{'t': 0.9, 'name': 'before'}, {'t': round(start + 6, 2), 'name': 'first'}, {'t': round(start + 22, 2), 'name': 'second'}, {'t': round(end + 3, 2), 'name': 'end'}],
            'audio': True}
    if a.film:
        plan['film'] = {'from': 0.0, 'to': plan['seconds'], 'every': 1 / 24}
    Path(a.out).write_text(json.dumps(plan, indent=1) + '\n')


if __name__ == '__main__':
    main()
