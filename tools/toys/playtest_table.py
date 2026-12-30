#!/usr/bin/env python3
"""Puts every toy's playtest side by side: one row a toy, from the playtest.json files under a directory.

    python3 tools/toys/playtest_table.py <dir> [--md out.md]

<dir> holds one directory per toy, each with the playtest.json that `<toy>-check playtest --out <that dir>`
wrote. The columns: how much moves in the first three seconds (the most in any tenth of a second, %), its
sound then, the median answer to a touch (the share of the screen it changed, %, and of the circle round
the finger), the slowest first answer (ms), how much of the answer is still there three seconds on, the
sound's answer (the touched sound's difference as a share of the untouched one's level), and how much moves
after two minutes alone. Then each toy's flags. Measured, not felt: see check_playtest.rs.
"""
import json
import statistics
import sys
from pathlib import Path


def row(p):
    r = json.loads(p.read_text())
    a = r.get('alone') or {}
    ans = r.get('answers') or []
    first = max((a.get('motion') or [0])[:3])
    late = (a.get('later_motion') or [[0, 0]])[-1][1]
    peak = statistics.median([x['peak'] for x in ans]) if ans else 0
    near = statistics.median([x['near_peak'] for x in ans]) if ans else 0
    lat = [x['latency_ms'] for x in ans]
    slow = None if not lat or any(v is None for v in lat) else max(lat)
    lasting = statistics.median([x['lasting'] for x in ans]) if ans else 0
    snd = [x['sound'] for x in ans if x.get('sound') is not None]
    sound = statistics.median(snd) if snd else None
    return {
        'toy': r['toy'], 'first': first, 'sound3': a.get('sound_3s', 0), 'peak': peak, 'near': near,
        'slow': slow, 'never': sum(v is None for v in lat), 'lasting': lasting, 'sound': sound, 'late': late,
        'flags': r.get('flags', []), 'game': r.get('game') is not None, 'line': r.get('demo_line'),
    }


def main():
    argv = sys.argv[1:]
    if '--md' in argv:
        i = argv.index('--md')
        argv = argv[:i] + argv[i + 2:]
    args = [a for a in argv if not a.startswith('--')]
    if len(args) != 1:
        sys.exit(__doc__)
    rows = [row(p) for p in sorted(Path(args[0]).glob('*/playtest.json'))]
    head = '| toy | moves at start % | sound at start | touch answer % | near finger % | slowest ms | lasting % | sound answer | moves at 2 min % |'
    out = [head, '|' + ' --- |' * 9]
    for r in rows:
        slow = 'never' if r['slow'] is None else f"{r['slow']:.0f}"
        if r['never'] and r['slow'] is None:
            slow = f"never ({r['never']} of 4)"
        snd = '-' if r['sound'] is None else f"{r['sound']:.2f}"
        out.append(
            f"| {r['toy']} | {r['first'] * 100:.1f} | {r['sound3']:.3f} | {r['peak'] * 100:.1f} | "
            f"{r['near'] * 100:.0f} | {slow} | {r['lasting'] * 100:.1f} | {snd} | {r['late'] * 100:.2f} |"
        )
    out.append('')
    for r in rows:
        if r['flags']:
            out.append(f"- **{r['toy']}**: " + '; '.join(r['flags']))
    text = '\n'.join(out) + '\n'
    if '--md' in sys.argv:
        Path(sys.argv[sys.argv.index('--md') + 1]).write_text(text)
    print(text)


if __name__ == '__main__':
    main()
