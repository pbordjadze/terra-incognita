#!/usr/bin/env python3
"""Writes Fiddlers' party plan: three players round an iPad flat on a table, each tapping their own crab
through a whole low tide and its end, each tapping when they see the hush end (the ring closing on their
crab), a reaction late: one keen and quick, one steady but often too soon, one slow, a fourth sitting down
halfway; then the next round started by a touch once the tide is in. The taps come from
`toys/fiddlers/examples/party.rs`, which plays these players against the toy's own beach so they can answer
it (built and run here with cargo; it prints each seat's visits as the toy will count them).

    python3 tools/toys/fiddlers/party_plan.py [out.json] [--size WxH --ppp n --film [--from s --to s]]

The default writes toys/fiddlers/plans/party.json at the 13-inch iPad's size. `--film` films the round (ten
frames a second, with the fingers' rings, so tools/toys/film.sh keeps the sound) from `--from` to `--to`:
the critics' evidence is `--size 1032x1376 --ppp 1 --film --from 20 --to 58`, the round's second half, its
end and the next started.
"""

import argparse
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def taps(size: tuple[float, float]) -> list[dict]:
    """The players' taps, from the example that plays them against the beach (all inert: the touch check plays
    a plan again without each touch, a whole round each, about a hundred times; the fingers plan holds Fiddlers'
    touches to doing something)."""
    out = subprocess.run(
        ['cargo', 'run', '--release', '-q', '-p', 'fiddlers', '--example', 'party', '--', str(size[0]), str(size[1])],
        cwd=ROOT / 'toys', check=True, capture_output=True, text=True)
    print(out.stderr.strip())
    return json.loads(out.stdout)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument('out', nargs='?', default=str(ROOT / 'toys/fiddlers/plans/party.json'))
    ap.add_argument('--size', default='2064x2752')
    ap.add_argument('--ppp', type=float, default=2.0)
    ap.add_argument('--film', action='store_true', help='film the round (heavy at full size)')
    ap.add_argument('--from', dest='start', type=float, default=0.0)
    ap.add_argument('--to', dest='end', type=float, default=58.0)
    a = ap.parse_args()
    w, h = (int(v) for v in a.size.split('x'))
    # the first tap starts the round
    events = taps((w / a.ppp, h / a.ppp))
    # once the tide is in and the winner's moment over, a touch starts the next low tide
    events.append({'t': 55.0, 'tap': 'seat 2', 'inert': True})
    events.append({'t': 56.5, 'tap': 'seat 2', 'inert': True})
    events.sort(key=lambda e: e['t'])
    plan = {
        '_': 'Three players round an iPad flat on a table, then a fourth: each taps their painted crab through a whole '
        'low tide, the hush closing a ring on each crab before the beach next waves; each visit is a rosette in their colour at their edge; the tide comes back, the printer closes in '
        'on the most visited male, his rosettes gather round him, the last female goes down to him and he follows '
        'her in; a touch starts the next. Written by tools/toys/fiddlers/party_plan.py.',
        'size': [w, h],
        'ppp': a.ppp,
        'seconds': 58,
        'fps': 24,
        'events': events,
        'shots': [{'t': 3.0, 'name': 'begun'}, {'t': 12.0, 'name': 'final-three'}, {'t': 30.0, 'name': 'final-four'},
                  {'t': 37.0, 'name': 'tide'}, {'t': 41.5, 'name': 'flood'}, {'t': 46.0, 'name': 'final-winner'},
                  {'t': 50.0, 'name': 'final-gathered'}, {'t': 57.5, 'name': 'again'}],
        'audio': True,
    }
    if a.film:
        plan['film'] = {'from': a.start, 'to': a.end, 'every': 0.1, 'fingers': True}
    Path(a.out).write_text(json.dumps(plan) + '\n')
    print(a.out, len(events), 'taps')


if __name__ == '__main__':
    main()
