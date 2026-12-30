#!/usr/bin/env python3
"""Draws where each of a plan's touches landed onto its rendered film, so a critic can see the touch and judge
what answered it: the kit's check rings a finger only while it is down (a tap is down 0.08 s, two frames), so
this adds a fingertip's print at each tap, hold and drag's landing and lift that fades over half a second, as a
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
            # a fingertip's print, full while it could be down, then fading: a warm oval pad with its darker
            # rim, longer than wide as a pressed fingertip is (not a white ring: that read as the toy's own UI)
            u = max(0.0, (t - (b - FADE)) / FADE)
            k = 1 - u
            rx, ry = 15 * ppp, 19 * ppp
            cx, cy = p[0] * ppp, p[1] * ppp
            box = [cx - rx, cy - ry, cx + rx, cy + ry]
            d.ellipse(box, fill=(236, 186, 150, int(165 * k)), outline=(110, 60, 38, int(230 * k)), width=int(2 * ppp))
            for j in (0.45, 0.75):
                d.arc([cx - rx * j, cy - ry * j, cx + rx * j, cy + ry * j], 200, 340, fill=(150, 95, 65, int(110 * k)), width=ppp)
        Image.alpha_composite(im, over).convert('RGB').save(path)
        touched += 1
    print(f'{touched} of {len(frames)} frames marked, {len(ms)} touches')


if __name__ == '__main__':
    main()
