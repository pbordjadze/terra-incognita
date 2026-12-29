#!/usr/bin/env python3
"""Xiangqi's figures: every piece of hide the toy lays on its screen, carved once here as the shadow troupes of
Hua County, Shaanxi, carve theirs (SOURCES.md): a hide scraped until evenly translucent, the design drawn on it,
openwork cut with a knife (there the hide is moved under a still knife; here every cut is a closed outline,
filled, at twice the sheet's resolution and brought down), dyed in the region's five colours (red, green and
black dyes, the yellow of the hide itself, and the white of the cuts, where the lamp shows through), then
pressed flat.

    python3 tools/toys/xiangqi/build.py [--font <MaShanZheng-Regular.ttf>] [--preview <png>]

Writes toys/xiangqi/data/hide.png and toys/xiangqi/data/hide.json. Never hand-edit them; rebuild.

hide.png, RGBA8, 2048 x 2464: in RGB, the colour of the lamp's light let through there (1 all of it, where the
hide is cut away or there is no piece; less through the hide and its dyes); in A, where there is hide at all.
The toy multiplies the light by RGB. The pieces: the fourteen discs (Red's seven kinds, then Black's), the legal point's rosette, the
ring round a disc that can be taken, the score's medallion (bare and dyed), a lamp flame, the board (a lattice
of hide strips with its river panel), a puppet's sleeve and its hand open and closed, the strength's lamp, a
rod, and the Long Corridor where the games are played (scenery.py).

hide.json: each piece's rectangle on the sheet (px: x, y, w, h), and for the board where its points are (the
first point's centre and the spacing, px).

The characters are carved from Ma Shan Zheng (SIL Open Font License 1.1, its authors at
https://github.com/googlefonts/mashanzheng), a brush hand like the discs' painted characters; with no --font it
is fetched from Google Fonts' repository into a cache beside this file's temporary directory. A cut character
would drop the hide inside its closed strokes (the inside of 口), so each such island is tied back by a bridge
across the nearest stroke, as a carver leaves one.
"""
import argparse
import json
import math
import tempfile
import urllib.request
from pathlib import Path

import numpy as np
from board import board
from carve import (
    BLACK,
    BLACK_CHARS,
    BOARD,
    CELL,
    GREEN,
    MARGIN,
    NATURAL,
    RED,
    RED_CHARS,
    SS,
    Canvas,
    G,
    H,
    W,
    bridges,
    glyph_mask,
)
from PIL import Image, ImageDraw, ImageFont
from puppet import hand, lamp, rod, sleeve
from scenery import corridor

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / 'toys' / 'xiangqi' / 'data'
FONT_URL = 'https://raw.githubusercontent.com/google/fonts/main/ofl/mashanzheng/MaShanZheng-Regular.ttf'


def font_path(given: str | None) -> Path:
    if given:
        return Path(given)
    cache = Path(tempfile.gettempdir()) / 'xiangqi-font' / 'MaShanZheng-Regular.ttf'
    if not cache.exists():
        cache.parent.mkdir(parents=True, exist_ok=True)
        urllib.request.urlretrieve(FONT_URL, cache)
    return cache


def disc(font, kind: int, black: bool, seed: int) -> np.ndarray:
    """One disc: a round of hide, its rim carved with plum blossoms, its field dyed, its character cut out."""
    c = Canvas(CELL, CELL)
    cx = cy = CELL / 2
    r = 112
    rim_dye = GREEN if black else NATURAL
    field_dye = BLACK if black else RED
    c.circle(cx, cy, r, dye=rim_dye)
    # plum blossoms round the rim: five petals cut about a centre left whole
    for k in range(18):
        a = 2 * math.pi * k / 18 + (0.1 if black else 0.0)
        px, py = cx + 0.9 * r * math.cos(a), cy + 0.9 * r * math.sin(a)
        for j in range(5):
            b = a + 2 * math.pi * j / 5
            c.circle(px + 3.6 * math.cos(b), py + 3.6 * math.sin(b), 2.6, cut=True)
    c.ring(cx, cy, 0.8 * r, 3.0, cut=True)
    c.circle(cx, cy, 0.755 * r, dye=field_dye)
    ch = (BLACK_CHARS if black else RED_CHARS)[kind]
    size = int(1.5 * r * SS)
    gm = glyph_mask(font, ch, size)
    at = (cx - size / SS / 2, cy - size / SS / 2)
    field = Image.new('L', (size, size), 0)
    ImageDraw.Draw(field).ellipse([size / 2 - 0.755 * r * SS, size / 2 - 0.755 * r * SS,
                                   size / 2 + 0.755 * r * SS, size / 2 + 0.755 * r * SS], fill=255)
    br = bridges(gm, field, 3.2 * SS)
    c.paste_mask(gm, at, cut=True)
    c.paste_mask(br, at, cut=False, dye=field_dye)
    return c.finish(seed)


def rosette(seed: int) -> np.ndarray:
    """The legal point's mark: a small round of hide dyed green, six petals cut round its eye."""
    c = Canvas(128, 128)
    c.circle(64, 64, 26, dye=GREEN)
    for j in range(6):
        b = 2 * math.pi * j / 6
        c.circle(64 + 13 * math.cos(b), 64 + 13 * math.sin(b), 6.5, cut=True)
    c.circle(64, 64, 4, cut=True)
    return c.finish(seed)


def capture_ring(seed: int) -> np.ndarray:
    """The ring laid round a disc that can be taken: red hide, cut with a run of small diamonds."""
    c = Canvas(CELL, CELL)
    c.ring(128, 128, 124, 13, dye=RED)
    for k in range(28):
        a = 2 * math.pi * k / 28
        x, y = 128 + 117.5 * math.cos(a), 128 + 117.5 * math.sin(a)
        c.poly([(x + 3.6, y), (x, y + 3.6), (x - 3.6, y), (x, y - 3.6)], cut=True)
    return c.finish(seed)


def medallion(won: bool, seed: int) -> np.ndarray:
    """A score's mark: a knot in a ring, bare hide until won, then dyed red."""
    c = Canvas(128, 128)
    dye = RED if won else NATURAL
    c.ring(64, 64, 44, 7, dye=dye)
    for j in range(4):
        b = math.pi / 4 + j * math.pi / 2
        c.ring(64 + 17 * math.cos(b), 64 + 17 * math.sin(b), 14, 5, dye=dye)
    if won:
        c.circle(64, 64, 10, dye=dye)
    return c.finish(seed)


def flame(seed: int) -> np.ndarray:
    """A lamp's flame: thin hide dyed yellow and red, its heart cut so the light burns through."""
    c = Canvas(128, 128)
    pts = [(64 + 24 * math.sin(t) * (1 - t / math.pi) ** 0.5 * math.sin(t / 2), 112 - 96 * t / math.pi)
           for t in np.linspace(0, math.pi, 40)]
    pts = [(64 - (x - 64), y) for x, y in pts[::-1]] + pts
    c.poly(pts, dye=np.array([1.0, 0.62, 0.28]))
    c.circle(64, 84, 9, cut=True)
    return c.finish(seed)


def compose(atlas: np.ndarray, piece: np.ndarray, x: int, y: int):
    h, w = piece.shape[:2]
    atlas[y:y + h, x:x + w] = piece


def main():
    ap = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    ap.add_argument('--font')
    ap.add_argument('--preview')
    a = ap.parse_args()
    font = ImageFont.truetype(str(font_path(a.font)), int(1.5 * 112 * SS * 0.86))

    atlas = np.zeros((H, W, 4))
    atlas[...] = [1, 1, 1, 0]
    rects = {}
    for black in (False, True):
        for k in range(7):
            x, y = k * CELL, CELL * int(black)
            compose(atlas, disc(font, k, black, 10 + k + 7 * int(black)), x, y)
            rects[f"{'black' if black else 'red'}-{k}"] = [x, y, CELL, CELL]
    small = [('mark', rosette(40), 1792, 0, 128), ('flame', flame(41), 1920, 128, 128),
             ('tally', medallion(False, 42), 1792, 128, 128), ('tally-won', medallion(True, 43), 1920, 0, 128)]
    for name, piece, x, y, s in small:
        compose(atlas, piece, x, y)
        rects[name] = [x, y, s, s]
    compose(atlas, capture_ring(44), 1792, 256)
    rects['ring'] = [1792, 256, CELL, CELL]
    big_font = ImageFont.truetype(str(font_path(a.font)), int(G * 0.62 * SS))
    compose(atlas, board(big_font, 50), BOARD[0], BOARD[1])
    rects['board'] = list(BOARD)
    for name, piece, rect in [('sleeve', sleeve(60), (1440, 512, 608, 224)),
                              ('hand-open', hand(False, 61), (1440, 736, 304, 304)),
                              ('hand-closed', hand(True, 62), (1744, 736, 304, 304)),
                              ('lamp', lamp(63), (1440, 1040, 304, 384)),
                              ('rod', rod(64), (1744, 1040, 304, 32)),
                              ('corridor', corridor(65), (0, 2112, 2048, 352))]:
        compose(atlas, piece, rect[0], rect[1])
        rects[name] = list(rect)
    OUT.mkdir(parents=True, exist_ok=True)
    img = Image.fromarray(np.clip(atlas * 255 + 0.5, 0, 255).astype(np.uint8), 'RGBA')
    img.save(OUT / 'hide.png', optimize=True)
    meta = {'_': 'Built by tools/toys/xiangqi/build.py; never hand-edit.', 'size': [W, H], 'rects': rects,
            'board': {'first': [MARGIN, MARGIN], 'spacing': G}}
    (OUT / 'hide.json').write_text(json.dumps(meta, indent=1) + '\n')
    if a.preview:
        lamp_lit = np.array([1.0, 0.82, 0.55])
        Image.fromarray(np.clip(atlas[..., :3] * lamp_lit * 255, 0, 255).astype(np.uint8), 'RGB').save(a.preview)


if __name__ == '__main__':
    main()
