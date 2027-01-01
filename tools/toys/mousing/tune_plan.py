#!/usr/bin/env python3
"""Finds hold lengths for Mousing's start plan so the scripted round catches and misses where it should.

The hunt is deterministic but a hold's outcome depends on where the vole is when the finger lands, so the
plan's holds are searched one after another: for each wanted moment, the start (a little later each try)
and the hold's length (0.25 to 1.65 s, clear of a tap) that gives the wanted outcome on its landing. The toy prints its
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

# (time, gesture, wanted outcome of its landing): two catches, a miss, a catch, two misses and the night,
# a tap in the dark bringing the morning, and the next round's first catch
WANT = [(13.8, 'hold', 'Catch'), (19.0, 'hold', 'Miss'), (21.6, 'hold', 'Catch'), (25.6, 'hold', 'Miss'), (28.0, 'hold', 'Miss'), (32.0, 'tap', None), (33.2, 'hold', 'Catch')]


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
                for hold in (x / 20 for x in range(5, 34)):
                    e = {'t': start, 'hold': 'vole', 'for': hold}
                    lines = run(check, base, events + [e], tmp)
                    # the touch must find the fox ready (a crouch as it lands), and the landing judged is that leap's
                    crouched = any(start - 0.01 <= at < start + 0.1 and 'Crouch' in line for (at, line) in lines)
                    landed = [line for (at, line) in lines if at > start + hold and 'Land' in line]
                    if crouched and landed and want in landed[0]:
                        found = e
                        break
                if found:
                    break
            print(t, found or 'none found', file=sys.stderr)
            events.append(found or {'t': t, 'hold': 'vole', 'for': 0.5})
    print(json.dumps(events))


if __name__ == '__main__':
    main()
