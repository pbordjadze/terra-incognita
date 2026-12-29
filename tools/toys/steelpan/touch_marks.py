#!/usr/bin/env python3
"""Draws where each of a plan's touches landed onto its rendered film, so a critic can see the touch and judge
what answered it: the kit's check rings a finger only while it is down (a tap is down 0.08 s, two frames), so
this adds a fingertip's mark at each tap, hold and drag's landing and lift that fades over half a second, as a
phone's "show touches" does. Reads the plan's point events and the film's timing; rewrites the frames in place.

    python3 tools/toys/steelpan/touch_marks.py toys/steelpan/plans/start.json <out-dir>/film
"""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

FADE = 0.5
TAP = 0.08


def marks(plan: dict) -> list[tuple[float, float, list[float]]]:
    """(start, end, point) for each mark: a tap's landing, a hold's and drag's lift."""
    out = []
    for e in plan['events']:
        if isinstance(e.get('tap'), list):
            out.append((e['t'], e['t'] + TAP + FADE, e['tap']))
        elif isinstance(e.get('hold'), list):
            end = e['t'] + e['for']
            out.append((e['t'], end + FADE, e['hold']))
        elif isinstance(e.get('drag'), list) and all(isinstance(p, list) for p in e['drag']):
            a, b = e['drag']
            out.append((e['t'], e['t'] + FADE, a))
            out.append((e['t'] + e['for'], e['t'] + e['for'] + FADE, b))
    return out


def main() -> None:
    plan = json.loads(Path(sys.argv[1]).read_text())
    film = Path(sys.argv[2])
    ppp = plan.get('ppp', 3)
    f = plan['film']
    every, start = f['every'], f.get('from', 0.0)
    ms = marks(plan)
    frames = sorted(film.glob('*.png'))
    touched = 0
    for i, path in enumerate(frames):
        t = start + i * every
        live = [(a, b, p) for a, b, p in ms if a <= t < b]
        if not live:
            continue
        im = Image.open(path).convert('RGBA')
        over = Image.new('RGBA', im.size, (0, 0, 0, 0))
        d = ImageDraw.Draw(over)
        for a, b, p in live:
            # full while it could be down, then fading; the ring opening a little as it goes
            u = max(0.0, (t - (b - FADE)) / FADE)
            alpha = int(200 * (1 - u))
            r = (22 + 8 * u) * ppp
            cx, cy = p[0] * ppp, p[1] * ppp
            d.ellipse([cx - r, cy - r, cx + r, cy + r], outline=(255, 255, 255, alpha), width=int(2.5 * ppp))
            d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(255, 255, 255, alpha // 6))
        Image.alpha_composite(im, over).convert('RGB').save(path)
        touched += 1
    print(f'{touched} of {len(frames)} frames marked, {len(ms)} touches')


if __name__ == '__main__':
    main()
