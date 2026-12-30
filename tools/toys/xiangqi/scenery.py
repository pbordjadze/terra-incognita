"""The place, as a scenery piece (build.py's): the Long Corridor of the Temple of Heaven park, where the games are
played, carved as the troupes carve their halls and gardens. Its elevation, left to right: a roof of green-glazed
tiles, their round ends in a row along the eave; the painted beam under it; a fretwork bracket between each pair of
red columns; and along the foot the bench with its curved back rail, where the players sit. Drawn by eye, not to
measure."""
import math

import numpy as np
from carve import GREEN, NATURAL, RED, Canvas

W, H = 2048, 352


def roof(c, bays):
    c.poly([(0, 18), (W, 18), (W, 96), (0, 96)], dye=GREEN)
    # the ridges of the tiles and the round tile-ends along the eave
    for x in range(10, W, 34):
        c.line((x, 24), (x, 84), 3.0, cut=True)
    for x in range(17, W, 34):
        c.circle(x, 98, 13, dye=GREEN)
        c.circle(x, 98, 5, cut=True)


def beam(c, bays, step):
    c.poly([(0, 112), (W, 112), (W, 150), (0, 150)], dye=RED)
    for k in range(bays):
        x0 = k * step + 30
        # a painted panel in each bay: a lozenge cut and a rosette at each end
        cx = x0 + step / 2 - 30
        c.poly([(cx - 46, 131), (cx, 118), (cx + 46, 131), (cx, 144)], dye=NATURAL)
        c.poly([(cx - 30, 131), (cx, 123), (cx + 30, 131), (cx, 139)], cut=True)
        for ex in (x0 + 14, x0 + step - 74):
            for j in range(6):
                b = 2 * math.pi * j / 6
                c.circle(ex + 7 * math.cos(b), 131 + 7 * math.sin(b), 3.2, cut=True)


def bracket(c, x0, x1):
    """The fretwork hung under the beam between two columns: a lattice of short strips."""
    top, bot = 150, 196
    c.line((x0, bot), (x1, bot), 6, dye=RED)
    for x in np.arange(x0 + 10, x1 - 5, 22):
        c.line((x, top), (x, bot), 4, dye=RED)
        c.line((x, top + 23), (x + 11, bot), 3, dye=RED)
        c.line((x + 11, top), (x, top + 23), 3, dye=RED)


def bench(c):
    """The bench along the foot, its back rail curving out over the edge (the 'beauty's lean')."""
    c.poly([(0, 300), (W, 300), (W, 318), (0, 318)], dye=RED)
    for x in range(20, W, 40):
        c.line((x, 300), (x - 8, 256), 4.0, dye=RED)
    c.line((0, 256), (W, 256), 6.0, dye=RED)


def corridor(seed: int) -> np.ndarray:
    c = Canvas(W, H)
    bays = 9
    step = W / bays
    roof(c, bays)
    beam(c, bays, step)
    for k in range(bays + 1):
        x = k * step
        c.poly([(x - 13, 150), (x + 13, 150), (x + 13, 340), (x - 13, 340)], dye=RED)
        if k < bays:
            bracket(c, x + 13, x + step - 13)
    bench(c)
    return c.finish(seed)
