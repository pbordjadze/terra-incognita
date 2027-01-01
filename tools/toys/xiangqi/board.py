"""The board as a scenery piece of carved hide (build.py's): one sheet scraped thin, its palaces dyed a light red and
its river a light green, the ten ranks and nine files, the palaces' diagonals and the marks at the cannons' and
soldiers' points cut through it so the lamp draws them in light; a frame carved with a key fret; the words 楚河 漢界
(the Chu river, the Han border) and waves cut through the river, the second turned to face the other player, as
boards in the park have them."""
import math
from itertools import pairwise

import numpy as np
from carve import BOARD, GREEN, MARGIN, NATURAL, RED, SS, Canvas, G, bridges, glyph_mask
from PIL import Image, ImageDraw

# the board's hide, scraped thinner than a figure's so the lamp comes through it pale and warm
THIN = np.array([0.97, 0.84, 0.58])
# its dyes, translucent: the palaces a light red, the river a light green, the rest the hide's own
PALACE = np.array([1.0, 0.74, 0.62])
WATER = np.array([0.74, 0.96, 0.80])
SLOT = 10.0  # a cut line's width, px
KNOT = 13.0  # the hide left whole round each point, px


def pt(f: float, r: float):
    return (MARGIN + G * f, MARGIN + G * (9 - r))


def slot(c, a, b, w=SLOT):
    """A line cut through the field from point `a` to point `b`, stopping short of both so a knot of hide is left
    at every point: each field between the lines is tied to its neighbours at the knots, as a carver leaves it."""
    (ax, ay), (bx, by) = a, b
    n = math.hypot(bx - ax, by - ay)
    ux, uy = (bx - ax) / n, (by - ay) / n
    c.line((ax + ux * KNOT, ay + uy * KNOT), (bx - ux * KNOT, by - uy * KNOT), w, cut=True)


def field(c):
    """The board's sheet: one piece of hide inside the frame, its palaces and river dyed."""
    w, h = BOARD[2], BOARD[3]
    e = 86
    c.poly([(e, e), (w - e, e), (w - e, h - e), (e, h - e)], dye=NATURAL)
    for r0 in (0, 7):
        (xa, ya), (xb, yb) = pt(3, r0 + 2), pt(5, r0)
        c.poly([(xa, ya), (xb, ya), (xb, yb), (xa, yb)], dye=PALACE)
    (xa, ya), (xb, yb) = pt(0, 5), pt(8, 4)
    c.poly([(xa, ya), (xb, ya), (xb, yb), (xa, yb)], dye=WATER)


def lattice(c):
    """The ten ranks and nine files cut through the field (the files broken by the river), the palaces' diagonals,
    and a pinhole at each point so an empty point glints."""
    for r in range(10):
        for f in range(8):
            slot(c, pt(f, r), pt(f + 1, r))
    for f in range(9):
        for r in range(9):
            if r == 4 and 0 < f < 8:
                continue
            slot(c, pt(f, r), pt(f, r + 1))
    for r0 in (0, 7):
        for (fa, ra), (fb, rb) in (((3, r0), (4, r0 + 1)), ((4, r0 + 1), (5, r0 + 2)),
                                   ((5, r0), (4, r0 + 1)), ((4, r0 + 1), (3, r0 + 2))):
            slot(c, pt(fa, ra), pt(fb, rb), SLOT * 0.8)
    for f in range(9):
        for r in range(10):
            x, y = pt(f, r)
            c.circle(x, y, 3.2, cut=True)


def marks(c):
    """The little corners cut round the cannons' and soldiers' starting points."""
    points = [(1, 2), (7, 2), (1, 7), (7, 7)] + [(f, r) for f in (0, 2, 4, 6, 8) for r in (3, 6)]
    off, arm = 0.13 * G, 0.2 * G
    for f, r in points:
        x, y = pt(f, r)
        for sx in (-1, 1):
            if (f == 0 and sx < 0) or (f == 8 and sx > 0):
                continue
            for sy in (-1, 1):
                ox, oy = x + sx * off, y + sy * off
                c.line((ox, oy), (ox + sx * arm, oy), 4.4, cut=True)
                c.line((ox, oy), (ox, oy + sy * arm), 4.4, cut=True)


def key_run(c, a, b, v0, v1, horiz: bool, unit: float, w: float):
    """A run of key fret along a band, from `a` to `b` along it and `v0` (outer) to `v1` (inner) across: two hooks
    a unit, one rising from each kept border, interlocking without touching, as a fretwork band is cut."""
    n = max(1, round((b - a) / unit))
    p = (b - a) / n
    h = v1 - v0

    def at(u, v):
        return (u, v) if horiz else (v, u)

    for k in range(n):
        u0 = a + k * p
        hooks = [[(0.06, 1.0), (0.06, 0.22), (0.62, 0.22), (0.62, 0.58), (0.36, 0.58)],
                 [(0.94, 0.0), (0.94, 0.78), (0.3, 0.78), (0.3, 0.42)]]
        for hook in hooks:
            pts = [at(u0 + fu * p, v0 + fv * h) for fu, fv in hook]
            for q0, q1 in pairwise(pts):
                c.line(q0, q1, w, dye=GREEN)


def frame(c):
    """The frame: a band of green hide cut away between two kept borders, a key fret left standing in it so the
    lamp shines through the fretwork; red rosettes at the corners; strips tying the lattice to it."""
    w, h = BOARD[2], BOARD[3]
    inset, band = 18, 72
    x0, y0, x1, y1 = inset, inset, w - inset, h - inset
    edge = 9.0
    # the two kept borders, the band between them open
    for d in (edge / 2, band - edge / 2):
        c.line((x0 + d, y0 + d), (x1 - d, y0 + d), edge, dye=GREEN)
        c.line((x0 + d, y1 - d), (x1 - d, y1 - d), edge, dye=GREEN)
        c.line((x0 + d, y0 + d), (x0 + d, y1 - d), edge, dye=GREEN)
        c.line((x1 - d, y0 + d), (x1 - d, y1 - d), edge, dye=GREEN)
    vo, vi = edge, band - edge
    sq = band
    key_run(c, x0 + sq, x1 - sq, y0 + vo, y0 + vi, True, 62, 6.0)
    key_run(c, x0 + sq, x1 - sq, y1 - vo, y1 - vi, True, 62, 6.0)
    key_run(c, y0 + sq, y1 - sq, x0 + vo, x0 + vi, False, 62, 6.0)
    key_run(c, y0 + sq, y1 - sq, x1 - vo, x1 - vi, False, 62, 6.0)
    mid = band / 2
    for cx, cy in [(x0 + mid, y0 + mid), (x1 - mid, y0 + mid), (x0 + mid, y1 - mid), (x1 - mid, y1 - mid)]:
        c.circle(cx, cy, band / 2 - 2, dye=RED)
        for j in range(5):
            b = math.pi / 2 + j * 2 * math.pi / 5
            c.circle(cx + 15 * math.cos(b), cy + 15 * math.sin(b), 8, cut=True)
        c.circle(cx, cy, 5, cut=True)


def river(c, font):
    """The river's panel: hide between the fifth ranks, waves cut along it, the words cut through."""
    (xa, ya), (xb, yb) = pt(0, 5), pt(8, 4)
    # waves: three rows of arcs, cut thin, between the words
    for row in range(3):
        y = ya + 34 + row * 41
        x = xa + 30 + (row % 2) * 20
        while x < xb - 40:
            if not (xa + 0.9 * G < x < xa + 3.3 * G or xa + 4.7 * G < x < xa + 7.1 * G):
                for t in np.linspace(0, math.pi, 9)[:-1]:
                    p = (x + 18 * (1 - math.cos(t)), y - 9 * math.sin(t))
                    q = (x + 18 * (1 - math.cos(t + math.pi / 8)), y - 9 * math.sin(t + math.pi / 8))
                    c.line(p, q, 3.4, cut=True)
            x += 40
    size = int(G * 0.92 * SS)
    cy = (ya + yb) / 2
    for chars, x_mid, turn in (('楚河', xa + 2.1 * G, False), ('漢界', xa + 5.9 * G, True)):
        for j, ch in enumerate(chars if not turn else chars[::-1]):
            gx = x_mid + (j - 0.5) * G * 0.95
            gm = glyph_mask(font, ch, size, turn=turn)
            field = Image.new('L', (size, size), 0)
            ImageDraw.Draw(field).rectangle([0, int(size * 0.06), size, int(size * 0.94)], fill=255)
            br = bridges(gm, field, 3.0 * SS)
            at = (gx - size / SS / 2, cy - size / SS / 2)
            c.paste_mask(gm, at, cut=True)
            c.paste_mask(br, at, cut=False, dye=WATER)


def board(font, seed: int) -> np.ndarray:
    c = Canvas(BOARD[2], BOARD[3], hide=THIN, grain=(0.01, 0.045))
    field(c)
    frame(c)
    river(c, font)
    lattice(c)
    marks(c)
    return c.finish(seed)
