#!/usr/bin/env python3
"""Howl's few words for a phone in the hand (the pad): each line set once here in Libertinus Serif, the app's
type (Globe/fonts), so the toy can scratch them into its wax itself, inside Terra as on its own.

    python3 tools/toys/howl/words.py

Writes toys/howl/data/words.png and toys/howl/data/words.json. Never hand-edit them; rebuild.

words.png, one channel (L8), ROW px a line: each line white on black, left-aligned at x = PAD, its baseline at
the same height in every row, set at SIZE px and brought down from 2x (an antialiased edge at any size).
words.json: {"row": ROW, "lines": [{"id": "...", "w": <px>}, ...]}, in the order of LINES, the row's index
being the line's. The toy's `words.rs` names the same ids in the same order.
"""
import json
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / 'toys' / 'howl' / 'data'
FONT = ROOT / 'Globe' / 'fonts' / 'LibertinusSerif-Regular.otf'
ROW = 112
SIZE = 78
PAD = 8
WIDTH = 2048

ORDINALS = ['first', 'second', 'third', 'fourth', 'fifth', 'sixth', 'seventh', 'eighth', 'ninth', 'tenth',
            'eleventh', 'twelfth', 'thirteenth', 'fourteenth', 'fifteenth']

LINES = [(f'wolf{i + 1}', f'You are the {o} wolf.') for i, o in enumerate(ORDINALS)] + [
    ('hold', 'Hold to howl.'),
    ('slide', 'Slide up or down to bend it.'),
    ('near', 'Someone is on your note.'),
    ('off', 'Slide off it.'),
    ('pack', 'The pack across the lake answered.'),
    ('lone', 'A lone wolf answered.'),
    ('none', 'No answer this time.'),
    ('wait', 'Waiting for the big screen.'),
    ('call', 'The naturalist howls. Answer.'),
]


def main() -> None:
    font = ImageFont.truetype(str(FONT), SIZE * 2)
    sheet = Image.new('L', (WIDTH, ROW * len(LINES)), 0)
    lines = []
    for i, (key, text) in enumerate(LINES):
        row = Image.new('L', (WIDTH * 2, ROW * 2), 0)
        d = ImageDraw.Draw(row)
        # the baseline at 0.72 of the row in every row, so lines set side by side agree
        d.text((PAD * 2, ROW * 2 * 0.72), text, font=font, fill=255, anchor='ls')
        w = int(d.textlength(text, font=font) / 2) + PAD * 2
        if w > WIDTH:
            raise SystemExit(f'{key}: {w} px is wider than the sheet')
        sheet.paste(row.resize((WIDTH, ROW), Image.Resampling.LANCZOS), (0, i * ROW))
        lines.append({'id': key, 'w': w})
    OUT.mkdir(parents=True, exist_ok=True)
    sheet.save(OUT / 'words.png', optimize=True)
    (OUT / 'words.json').write_text(json.dumps({'row': ROW, 'lines': lines}, indent=1) + '\n')
    print(f'{len(LINES)} lines, {sheet.size[0]}x{sheet.size[1]}')


if __name__ == '__main__':
    main()
