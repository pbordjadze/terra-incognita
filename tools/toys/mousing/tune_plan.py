#!/usr/bin/env python3
"""Finds hold lengths for Mousing's start plan so the scripted round catches and misses where it should.

The hunt is deterministic but a hold's outcome depends on where the vole is when the finger lands, so the
plan's holds are searched one after another: for each wanted moment, the start (a little later each try)
and the hold's length (0.2 to 1.65 s) that gives the wanted outcome on its landing. The toy prints its
events with MOUSING_LOG=1. Writes the plan's events to stdout as JSON; paste them into
toys/mousing/plans/start.json.

    cd toys && cargo build --release -p mousing --bin mousing-check
    python3 ../tools/toys/mousing/tune_plan.py [path/to/mousing-check]
"""

import json
import os
import re
import subprocess
import sys
import tempfile

# (time, gesture, wanted outcome of its landing)
WANT = [(13.0, 'hold', 'Catch'), (15.6, 'hold', 'Catch'), (19.4, 'tap', None), (20.4, 'hold', 'Miss'), (23.0, 'hold', 'Catch')]


def run(check: str, base: dict, events: list, tmp: str) -> list[tuple[float, str]]:
    plan = dict(base, events=events, shots=[], audio=False)
    plan.pop('film', None)
    path = os.path.join(tmp, 'plan.json')
    with open(path, 'w') as f:
        json.dump(plan, f)
    env = dict(os.environ, MOUSING_LOG='1')
    out = subprocess.run([check, 'play', path, os.path.join(tmp, 'out'), '--size', '295x639', '--ppp', '0.75'], env=env, capture_output=True, text=True, check=True).stderr
    lines = []
    for line in out.splitlines():
        m = re.search(r'mousing t=([\d.]+)', line)
        if m:
            lines.append((float(m.group(1)), line))
    return lines


def main() -> None:
    here = os.path.dirname(os.path.abspath(__file__))
    toys = os.path.join(here, '..', '..', '..', 'toys')
    check = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.environ.get('CARGO_TARGET_DIR', os.path.join(toys, 'target')), 'release', 'mousing-check')
    with open(os.path.join(toys, 'mousing', 'plans', 'start.json')) as f:
        base = json.load(f)
    events: list = []
    with tempfile.TemporaryDirectory() as tmp:
        for t, kind, want in WANT:
            if kind == 'tap':
                events.append({'t': t, 'tap': 'vole'})
                continue
            found = None
            for start in (t, t + 0.4, t + 0.8, t + 1.2):
                for hold in (x / 20 for x in range(4, 34)):
                    e = {'t': start, 'hold': 'vole', 'for': hold}
                    landed = [line for (at, line) in run(check, base, events + [e], tmp) if at > start + hold and 'Land' in line]
                    if landed and want in landed[0]:
                        found = e
                        break
                if found:
                    break
            print(t, found or 'none found', file=sys.stderr)
            events.append(found or {'t': t, 'hold': 'vole', 'for': 0.5})
    print(json.dumps(events))


if __name__ == '__main__':
    main()
