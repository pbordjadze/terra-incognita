#!/usr/bin/env python3
"""Writes Fiddlers' party plan: three players round an iPad flat on a table, each tapping their own crab
through a whole low tide and its end, one keen and early, one steady, one late, with a fourth joining
halfway, and the next round started by a touch once the tide is in.

    python3 tools/toys/fiddlers/party_plan.py [out.json] [--size WxH --ppp n --film]

The default writes toys/fiddlers/plans/party.json at the 13-inch iPad's size.
"""

import argparse
import json
import random
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def taps(seat: str, start: float, end: float, every: float, spread: float, rng: random.Random) -> list[dict]:
    out = []
    t = start
    while t < end:
        # (inert: the touch check plays a plan again without each touch, a whole round each, 141 times; the
        # fingers plan holds Fiddlers' touches to doing something)
        out.append({'t': round(t, 3), 'tap': seat, 'inert': True})
        t += every + rng.uniform(-spread, spread)
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument('out', nargs='?', default=str(ROOT / 'toys/fiddlers/plans/party.json'))
    ap.add_argument('--size', default='2064x2752')
    ap.add_argument('--ppp', type=float, default=2.0)
    ap.add_argument('--film', action='store_true', help='film the round (heavy at full size)')
    a = ap.parse_args()
    w, h = (int(v) for v in a.size.split('x'))
    rng = random.Random(23)
    events = []
    # the first tap starts the round
    events += taps('seat 0', 1.0, 62.0, 1.25, 0.12, rng)
    events += taps('seat 2', 1.6, 62.0, 1.6, 0.35, rng)
    events += taps('seat 4', 2.3, 62.0, 2.1, 0.5, rng)
    events += taps('seat 3', 30.0, 62.0, 1.4, 0.25, rng)
    # once the tide is in, a touch starts the next low tide
    events.append({'t': 72.0, 'tap': 'seat 2', 'inert': True})
    events.append({'t': 73.5, 'tap': 'seat 2', 'inert': True})
    events.sort(key=lambda e: e['t'])
    plan = {
        '_': 'Three players round an iPad flat on a table, then a fourth: each taps the crab in front of them through a '
        'whole low tide; visits are pressed into the mud at their edges; the tide comes back, everyone goes down, the '
        'last female goes to the male with most visits and he follows her in; a touch starts the next. Written by '
        'tools/toys/fiddlers/party_plan.py.',
        'size': [w, h],
        'ppp': a.ppp,
        'seconds': 76,
        'fps': 24,
        'events': events,
        'shots': [{'t': 3.0, 'name': 'begun'}, {'t': 20.0, 'name': 'three'}, {'t': 45.0, 'name': 'four'},
                  {'t': 58.0, 'name': 'tide'}, {'t': 62.5, 'name': 'flood'}, {'t': 66.0, 'name': 'chosen'},
                  {'t': 71.0, 'name': 'sealed'}, {'t': 75.5, 'name': 'again'}],
        'audio': True,
    }
    if a.film:
        plan['film'] = {'from': 0, 'to': 76, 'every': 1 / 24, 'fingers': True}
    Path(a.out).write_text(json.dumps(plan) + '\n')
    print(a.out, len(events), 'taps')


if __name__ == '__main__':
    main()
