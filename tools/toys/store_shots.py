#!/usr/bin/env python3
"""The App Store's screenshots of Terra, from the app itself: Terra's own plans played by the headless check at
the store's sizes, with the iPhone's own chrome (`native_chrome`: its glass buttons, the sheet, the titles,
drawn by tools/kit/shell_text.py), and the chosen frames copied out in order as PNG without alpha.

    cd toys && cargo build --release -p terra --bin terra-check && cd ..
    python3 tools/toys/assets.py terra --link
    python3 tools/toys/store_shots.py <out-dir> [--sizes iphone-6.9,iphone-6.3,ipad-13]

Writes `<out-dir>/<size>/01-<name>.png`… (about three minutes on four cores) and `<out-dir>/<size>.png`, a
contact sheet. Re-run it whenever a toy, the shell or the in-app text changes what these frames show. The shots
are frames between a plan's opening of its toy and its return to the Earth (`x0`…`x5`), or the plan's own.
The sizes are App Store Connect's: iPhone 6.9" (1320 x 2868) and 6.3" (1206 x 2622), iPad 13" (2064 x 2752).
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
CHECK = ROOT / 'toys' / 'target' / 'release' / 'terra-check'
PLANS = ROOT / 'toys' / 'terra' / 'plans'
SIZES = {'iphone-6.9': (1320, 2868, 3), 'iphone-6.3': (1206, 2622, 3), 'ipad-13': (2064, 2752, 2)}

# (name, plan, shot, the toy that must be open then): the Earth first, then a card, then the toys. A plan's taps
# find its light at an iPhone's zoom; at another size its light may gather with a neighbour's and another toy
# open, and that shot is left out of that size's set (said so).
PICKS = [
    ('earth', 'start', 'alive', None),
    ('card', 'murmuration', 'card', None),
    ('murmuration', 'murmuration', 'x3', 'Murmuration'),
    ('sardines', 'sardines', 'x2', 'The Sardine Run'),
    ('quake', 'quake', 'x4', 'The Quake'),
    ('bats', 'bats', 'x3', 'Bats'),
    ('mosquito-bay', 'biobay', 'x4', 'Mosquito Bay'),
    ('lights', 'aurora', 'x1', 'The Lights'),
    ('silver-dragon', 'bore', 'x5', 'The Silver Dragon'),
    ('museum', 'museum', 'animation', 'Murmuration'),
]


def plan(name):
    """Terra's plan, its film and sound off, the iPhone's chrome on, stopped at its last shot; a toy's visit
    gets six frames spread between opening and leaving. Mosquito Bay is stirred, as it is played."""
    d = json.loads((PLANS / f'{name}.json').read_text())
    d.pop('film', None)
    d.pop('audio', None)
    d['native_chrome'], d['strict_taps'] = True, False
    ev = d['events']
    opened = [e['t'] for e in ev if e.get('tap') == 'card']
    left = [e['t'] for e in ev if e.get('tap') == 'earth']
    if opened and left and name != 'museum':
        a, b = opened[0] + 1.5, left[-1] - 0.2
        d['shots'] = [s for s in d['shots'] if s['t'] < b] + [{'t': round(a + k * (b - a) / 5, 2), 'name': f'x{k}'} for k in range(6)]
    last = max(s['t'] for s in d['shots'])
    d['events'] = [e for e in ev if e['t'] <= last]
    d['seconds'] = round(last + 0.2, 2)
    if name == 'biobay':
        for k, t in enumerate([2.5, 3.4, 4.3, 5.2]):
            d['events'].append({'t': round(opened[0] + t, 2), 'drag': [[80 + k * 20, 420 + k * 60], [360 - k * 20, 560 + k * 40]], 'for': 0.7})
    return d


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('out', type=Path)
    ap.add_argument('--sizes', default=','.join(SIZES))
    a = ap.parse_args()
    plans = a.out / 'plans'
    plans.mkdir(parents=True, exist_ok=True)
    for p in sorted({p for _, p, _, _ in PICKS}):
        (plans / f'{p}.json').write_text(json.dumps(plan(p), indent=1))
    for size in a.sizes.split(','):
        w, h, k = SIZES[size]
        frames = a.out / 'frames' / size
        # (one thread: plays in parallel threads share the GPU device and have tripped its error scopes)
        r = subprocess.run([str(CHECK), 'play-all', str(plans), str(frames), '--size', f'{w}x{h}', '--ppp', str(k), '-j', '1'],
                           cwd=ROOT / 'toys', capture_output=True, text=True, check=False)
        if r.returncode:
            sys.exit(f'{size}: the check failed\n{r.stdout[-2000:]}{r.stderr[-2000:]}')
        subprocess.run([sys.executable, str(ROOT / 'tools' / 'kit' / 'shell_text.py'), str(frames)], check=True, stdout=subprocess.DEVNULL)
        dest = a.out / size
        dest.mkdir(parents=True, exist_ok=True)
        thumbs, i = [], 0
        for name, p, shot, toy in PICKS:
            j = frames / p / f'{shot}.shell.json'
            about = (json.loads(j.read_text())['chrome'].get('about') or {}) if j.exists() else {}
            if toy and about.get('name') != toy:
                print(f'{size}: {name} left out: {about.get("name")} was open, not {toy}')
                continue
            i += 1
            src = frames / p / f'{shot}.shell.png'
            src = src if src.exists() else frames / p / f'{shot}.png'
            im = Image.open(src).convert('RGB')  # (the store refuses an alpha channel)
            assert im.size == (w, h), f'{src}: {im.size}, not {(w, h)}'
            im.save(dest / f'{i:02d}-{name}.png')
            thumbs.append(im.resize((w * 600 // h, 600)))
        sheet = Image.new('RGB', (sum(t.width + 8 for t in thumbs), 600), (24, 24, 26))
        x = 0
        for t in thumbs:
            sheet.paste(t, (x, 0))
            x += t.width + 8
        sheet.save(a.out / f'{size}.png')
        print(f'{size}: {i} shots in {dest}')


if __name__ == '__main__':
    main()
