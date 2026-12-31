#!/usr/bin/env python3
"""A contact sheet of a check's shots, for looking at La Quebrada's renders while building it: every PNG
named by its time in <out>, in order, at a third of their size, four to a row.

    python3 tools/toys/quebrada/sheet.py <out-dir> <sheet.png> [--scale 0.33] [--cols 4]
"""
import argparse
from pathlib import Path

from PIL import Image


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument('out')
    ap.add_argument('sheet')
    ap.add_argument('--scale', type=float, default=0.33)
    ap.add_argument('--cols', type=int, default=4)
    a = ap.parse_args()
    shots = sorted(p for p in Path(a.out).glob('*.png') if p.stem.replace('.', '').isdigit())
    if not shots:
        raise SystemExit(f'no shots in {a.out}')
    ims = [Image.open(p).convert('RGB') for p in shots]
    w, h = (int(ims[0].width * a.scale), int(ims[0].height * a.scale))
    rows = (len(ims) + a.cols - 1) // a.cols
    sheet = Image.new('RGB', (w * min(a.cols, len(ims)), h * rows), 'black')
    for i, im in enumerate(ims):
        sheet.paste(im.resize((w, h)), ((i % a.cols) * w, (i // a.cols) * h))
    sheet.save(a.sheet)


if __name__ == '__main__':
    main()
