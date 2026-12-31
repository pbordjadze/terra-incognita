#!/usr/bin/env python3
"""Writes a plan of three people playing Castells on a phone flat on the table, each catching the tower
where it leans, until one wins the night: the evidence a critic watches for the score and the ending.

    python3 tools/toys/castells/table_plan.py <castells-check> <out-plan.json> [--seconds 240] [--fps 20] [--ipad]

A plan can't watch the tower, so this plays it: it runs the plan so far with `CASTELLS_TRACE=1` (the toy
prints its tower and score every step), plays each seat's person over the trace (a finger held in the
middle to raise the tower, and one put down at the side the tower leans to once it leans far enough for
that person, lifted when it leans away), adds the first finger the trace shows a person would put down or
lift, and plays again, until nothing more is added or a seat has won. The toy is deterministic for one
size and frame rate, so the plan written plays the same night again (render it at the same size in points
and the same fps; the ppp may differ). Seats as the kit lays out three round a phone (`seats.rs`): the
bottom third, and the upper two thirds' right and left halves.
"""
import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

W, H = 393, 852
# Each person: where their fingers go for each side (None: they can't reach it), the middle finger that
# raises the tower, and how far over (a share of a fall) they wait before catching it.
PHONE = [
    {'seat': 0, 'left': [70, 770], 'right': [323, 770], 'middle': [196, 800], 'wait': 0.3},
    {'seat': 1, 'left': None, 'right': [340, 420], 'middle': None, 'wait': 0.24},
    {'seat': 2, 'left': [52, 430], 'right': None, 'middle': [170, 470], 'wait': 0.2},
]
# An iPad (13-inch) flat on the table, four seats (bottom, right, top, left), three of them played.
IPAD = [
    {'seat': 0, 'left': [150, 1250], 'right': [880, 1250], 'middle': [516, 1300], 'wait': 0.3},
    {'seat': 1, 'left': None, 'right': [960, 700], 'middle': [640, 800], 'wait': 0.22},
    {'seat': 3, 'left': [70, 700], 'right': None, 'middle': [400, 800], 'wait': 0.24},
]
PEOPLE = PHONE


def trace(check, plan):
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / 'p.json'
        p.write_text(json.dumps(plan))
        r = subprocess.run([check, 'play', str(p), str(Path(d) / 'out'), '--no-tap-check'],
                           capture_output=True, text=True, env={'CASTELLS_TRACE': '1', 'PATH': '/usr/bin:/bin'},
                           check=False)
    rows = []
    for line in r.stderr.splitlines():
        if not line.startswith('trace '):
            continue
        f = line.split(' ', 6)
        rest = f[6]
        scores = json.loads(rest[rest.rindex('['):])
        rows.append({'t': float(f[1]), 'stage': f[2], 'lean': float(f[4]), 'over': float(f[5]), 'scores': scores})
    if not rows:
        sys.exit(f'no trace from {check}: {r.stderr[-400:]}')
    return rows


def replay(e, state):
    """What a planned event does to its person's fingers."""
    st = state[e['who']]
    if e['kind'] == 'aim':
        st['aim'] = e if 'down' in e else None
        st['away'] = 0.0
    else:
        st['mid'] = 'down' in e


def middle(row, who, p, st, by_t, ids):
    """The finger in the middle: down while the pinya forms, lifted after a fall (back for the next)."""
    if not p['middle']:
        return None
    if not st['mid'] and row['stage'] == 'Forming':
        return {'t': row['t'], 'who': who, 'kind': 'mid', 'id': ids, 'down': p['middle']}
    if st['mid'] and row['stage'] == 'Fallen':
        m = next(e for e in reversed(by_t) if e['who'] == who and e['kind'] == 'mid')
        return {'t': row['t'], 'who': who, 'kind': 'mid', 'id': m['id'], 'up': p['middle']}
    return None


def aim(row, dt, who, p, st, ids):
    """The catching finger: down at the side the tower leans to once it leans far enough, up as it leans away."""
    t = row['t']
    standing = row['stage'] in ('Climbing', 'Aleta', 'Descending')
    side = 'right' if row['lean'] > 0 else 'left'
    if st['aim'] is None:
        if standing and row['over'] >= p['wait'] and p[side]:
            return {'t': t, 'who': who, 'kind': 'aim', 'id': ids, 'down': p[side]}
        return None
    at = st['aim']['down']
    toward = (at[0] > W / 2) == (row['lean'] > 0)
    st['away'] = 0.0 if toward and standing else st['away'] + dt
    if st['away'] > 0.35 or t - st['aim']['t'] > 3.5:
        return {'t': t, 'who': who, 'kind': 'aim', 'id': st['aim']['id'], 'up': at}
    return None


def decide(rows, events, people, start):
    """The first event a person would add after `start`, from the trace (None: nothing more)."""
    state = [{'aim': None, 'away': 0.0, 'mid': False} for _ in people]
    ids = max([e['id'] + 1 for e in events], default=100)
    by_t = sorted(events, key=lambda e: e['t'])
    k, last = 0, 0.0
    for row in rows:
        dt, last = row['t'] - last, row['t']
        # replay what the plan already holds, to know each person's fingers as the trace goes
        while k < len(by_t) and by_t[k]['t'] <= row['t'] + 1e-9:
            replay(by_t[k], state)
            k += 1
        if row['t'] <= start + 1e-9:
            continue
        for who, p in enumerate(people):
            e = middle(row, who, p, state[who], by_t, ids) or aim(row, dt, who, p, state[who], ids)
            if e:
                return e
    return None


def to_plan(events, seconds, fps):
    ev = []
    for e in sorted(events, key=lambda e: e['t']):
        k = 'down' if 'down' in e else 'up'
        ev.append({'t': round(e['t'], 4), k: e[k], 'id': e['id']})
    return {'size': [W, H], 'ppp': 1, 'seconds': seconds, 'fps': fps, 'events': ev, 'shots': []}


def main():
    ap = argparse.ArgumentParser(description=(__doc__ or '').split('\n')[0])
    ap.add_argument('check')
    ap.add_argument('out', type=Path)
    ap.add_argument('--seconds', type=float, default=240.0)
    ap.add_argument('--fps', type=float, default=20.0)
    ap.add_argument('--ipad', action='store_true', help='four seats round a 13-inch iPad (1032x1376 points)')
    a = ap.parse_args()
    global W, H, PEOPLE
    if a.ipad:
        W, H, PEOPLE = 1032, 1376, IPAD
    events = []
    start = 0.0
    for _ in range(600):
        rows = trace(a.check, to_plan(events, a.seconds, a.fps))
        won = next((r for r in rows if max(r['scores']) >= 3), None)
        e = decide([r for r in rows if won is None or r['t'] <= won['t']], events, PEOPLE, start)
        if e is None:
            break
        events.append(e)
        start = e['t']
        print(f"{e['t']:7.2f} seat {PEOPLE[e['who']]['seat']} {e['kind']} {'down' if 'down' in e else 'up'}", flush=True)
    rows = trace(a.check, to_plan(events, a.seconds, a.fps))
    won = next((r for r in rows if max(r['scores']) >= 3), None)
    print('won at', won and won['t'], 'scores', (won or rows[-1])['scores'])
    a.out.write_text(json.dumps(to_plan(events, a.seconds, a.fps)) + '\n')


if __name__ == '__main__':
    main()
