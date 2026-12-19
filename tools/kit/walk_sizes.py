#!/usr/bin/env python3
"""Terra's chrome walked at every screen it ships to: the steam press's walkthrough (painting-company
process/steam-press.md › walkthrough), from the kit's headless frames.

Plays Terra's plans (the ones about its chrome by default) at an iPhone SE, an iPhone Pro Max, an iPad (both
ways up), a small Android phone, a phone on its side and a desktop browser's window, draws the iPhone's chrome on
each shot (`shell_text.py`), and lays each plan's shots out as one sheet, a row per size, for a critic to judge:

    cargo build --release -p terra --bin terra-check          # in toys/
    python3 tools/toys/assets.py terra --link
    python3 tools/kit/walk_sizes.py <out-dir> [--sizes se,ipad] [--plans info,rules|doors] [-j 2]

Writes `<out-dir>/<size>/<plan>/...` and `<out-dir>/sheets/<plan>.png`, and fails if a plan fails at a size or the chrome
overlaps itself on a shot (`shell_text.py`'s CLASH lines), or a tagline would be cut short at a size (`taglines`). Lavapipe is slow at an iPad's pixels:
the default plans take about 15 minutes on four cores, `doors` (all 47) about 20 with `-j 3`. The sizes are points and pixels a point, as the devices'.
"""
import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
CHECK = ROOT / 'toys' / 'target' / 'release' / 'terra-check'
FONT = '/usr/share/fonts/opentype/inter/Inter-Regular.otf'

# name: (points wide, points tall, pixels a point)
SIZES = {
    'se': (375, 667, 2),
    'promax': (440, 956, 3),
    'ipad': (820, 1180, 2),
    'ipad-land': (1180, 820, 2),
    'android': (360, 640, 2),
    'phone-land': (667, 375, 2),
    'desktop': (1440, 900, 1),
}
PLANS = ['start', 'first-launch', 'info', 'rules', 'museum', 'first-home', 'quake', 'schumann', 'first-info']
# (`--plans doors`: every plan that opens one toy through its light, named for it, as the walk's deeper pass;
# these are the plans about Terra's own chrome, not one toy's, and the first-* ones)
CHROME = {'start', 'info', 'rules', 'museum', 'every', 'new', 'pinch'}


def doors():
    return sorted(p.stem for p in (ROOT / 'toys' / 'terra' / 'plans').glob('*.json')
                  if p.stem not in CHROME and not p.stem.startswith('first-'))
ROW_H = 420


def play(out, plans, sizes, jobs):
    tmp = out / 'plans'
    failed = False
    tmp.mkdir(parents=True, exist_ok=True)
    # (play-all plays the whole folder: an earlier run's plans left in it would be played again)
    for stale in tmp.glob('*.json'):
        stale.unlink()
    for p in plans:
        plan = json.loads((ROOT / 'toys' / 'terra' / 'plans' / f'{p}.json').read_text())
        # (a plan's taps are timed for its own size: at another the lights part sooner, so a strict tap that
        # finds nothing new is the plan's, not the chrome's)
        plan.pop('strict_taps', None)
        # (the walk judges its shots; a film is minutes of lavapipe at an iPad's pixels that no sheet shows)
        plan.pop('film', None)
        (tmp / f'{p}.json').write_text(json.dumps(plan))
    for s in sizes:
        w, h, k = SIZES[s]
        r = subprocess.run([str(CHECK), 'play-all', str(tmp), str(out / s), '--size', f'{w * k}x{h * k}', '--ppp', str(k),
                            '-j', str(jobs)], capture_output=True, text=True, cwd=ROOT / 'toys', check=False)
        (out / f'{s}.log').write_text(r.stdout + r.stderr)
        print(f'{s}: {"ok" if r.returncode == 0 else "FAILED (see " + s + ".log)"}')
        failed |= r.returncode != 0
        r = subprocess.run([sys.executable, str(ROOT / 'tools' / 'kit' / 'shell_text.py'), str(out / s)], check=False,
                           stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
        print(r.stderr, end='')
        failed |= r.returncode != 0
    return failed


def sheets(out, plans, sizes):
    font = ImageFont.truetype(FONT, 22)
    (out / 'sheets').mkdir(parents=True, exist_ok=True)
    for p in plans:
        names = [json.loads((ROOT / 'toys' / 'terra' / 'plans' / f'{p}.json').read_text())['shots']]
        names = [s['name'] for s in names[0]]
        rows = []
        for s in sizes:
            row = []
            for n in names:
                d = out / s / p
                f = d / f'{n}.shell.png' if (d / f'{n}.shell.png').exists() else d / f'{n}.png'
                if f.exists():
                    im = Image.open(f).convert('RGB')
                    row.append(im.resize((round(im.width * ROW_H / im.height), ROW_H)))
                else:
                    # (a shot this size didn't make: a red tile keeps the columns under their names)
                    w, h, _ = SIZES.get(s, (ROW_H, ROW_H, 1))
                    row.append(Image.new('RGB', (round(w * ROW_H / h), ROW_H), (90, 20, 20)))
            rows.append((s, row))
        width = max((sum(i.width + 8 for i in r) for _, r in rows), default=0) + 160
        sheet = Image.new('RGB', (width, len(rows) * (ROW_H + 12) + 40), (24, 24, 26))
        d = ImageDraw.Draw(sheet)
        d.text((12, 8), f'{p}: ' + ', '.join(names), fill=(230, 230, 230), font=font)
        for j, (s, row) in enumerate(rows):
            y = 40 + j * (ROW_H + 12)
            d.text((12, y + ROW_H // 2), s, fill=(200, 200, 200), font=font)
            x = 160
            for im in row:
                sheet.paste(im, (x, y))
                x += im.width + 8
        sheet.save(out / 'sheets' / f'{p}.png')
        print(out / 'sheets' / f'{p}.png')


def taglines(sizes):
    """Every tagline (terra's words.rs `TAGLINES`) set as the iPhone's frame sets the Earth's title line
    (`shell_text.py`), at each size, with the info mark up (the most a corner takes on the Earth): fails where one
    would be cut short. Measured, not played: seconds."""
    sys.path.insert(0, str(ROOT / 'tools' / 'kit'))
    # (beside this file; imported here, once the path holds it)
    import shell_text

    src = (ROOT / 'toys' / 'terra' / 'src' / 'words.rs').read_text()
    block = src[src.index('pub const TAGLINES'):]
    lines = re.findall(r'"([^"]*)"', block[: block.index('];')])
    d = ImageDraw.Draw(Image.new('RGB', (1, 1)))
    failed = False
    for s in sizes:
        w, _, k = SIZES[s]
        room = shell_text.title_room(w, {'mark': {'what': 'demo'}})
        for t in lines:
            rows, size = shell_text.title_lines(d, t, room, k)
            if len(rows) > 2:
                print(f'CUT {s}: the tagline "{t}" needs {len(rows)} lines in {room:.0f} points', file=sys.stderr)
                failed = True
            elif len(rows) == 2 or size < 13:
                print(f'{s}: "{t}" {"in two lines" if len(rows) == 2 else f"at {size:.2f} points"}')
    print(f'taglines: {len(lines)} at {len(sizes)} sizes, {"some cut" if failed else "none cut"}')
    return failed


def main():
    a = argparse.ArgumentParser(description=(__doc__ or '').split('\n')[0])
    a.add_argument('out', type=Path)
    a.add_argument('--sizes', default=','.join(SIZES))
    a.add_argument('--plans', default=','.join(PLANS))
    a.add_argument('-j', type=int, default=2)
    a.add_argument('--sheets-only', action='store_true', help='lay out what an earlier run played')
    o = a.parse_args()
    sizes = o.sizes.split(',')
    plans = doors() if o.plans == 'doors' else o.plans.split(',')
    failed = taglines(sizes)
    failed = (not o.sheets_only and play(o.out, plans, sizes, o.j)) or failed
    sheets(o.out, plans, sizes)
    sys.exit(1 if failed else 0)


if __name__ == '__main__':
    main()
