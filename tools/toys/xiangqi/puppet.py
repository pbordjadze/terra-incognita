"""The toy's hand (build.py's): a puppet's forearm in its sleeve and its hand, open and closed, jointed at the wrist
where its rod is tied, as the troupes' figures' hands are worked by rods of their own; the oil lamp whose flames
are the toy's strength; and a rod. Drawn here by eye in the manner of Hua County's figures: a sleeve dyed green and
cut with clouds and plum blossoms, its cuff red, the hand left the colour of the hide with its creases cut."""
import math
from itertools import pairwise

import numpy as np
from carve import BLACK, GREEN, NATURAL, RED, Canvas


def sleeve(seed: int) -> np.ndarray:
    """The forearm in its sleeve, shoulder end left, wrist right at (586, 112)."""
    c = Canvas(608, 224)
    top = [(0, 40), (120, 34), (260, 38), (400, 54), (520, 72), (572, 80)]
    bot = [(572, 144), (520, 150), (440, 170), (380, 200), (330, 214), (280, 204), (200, 186), (100, 184), (0, 188)]
    c.poly(top + bot, dye=GREEN)
    # the cuff: a red band at the wrist
    c.poly([(510, 70), (572, 80), (572, 144), (510, 152)], dye=RED)
    for y in range(88, 140, 12):
        c.circle(541, y, 3.2, cut=True)
    # a border cut inside the edge, then rows of clouds and plum blossoms
    for (ax, ay), (bx, by) in pairwise(top):
        if bx <= 500:
            c.line((ax, ay + 11), (bx, by + 11), 3.0, cut=True)
    for x in range(40, 480, 46):
        for row, y in enumerate((80, 118, 156)):
            if y > 186 - 0.0 * x:
                continue
            xx = x + (row % 2) * 23
            if row == 1:
                for j in range(5):
                    b = 2 * math.pi * j / 5
                    c.circle(xx + 7 * math.cos(b), y + 7 * math.sin(b), 4.6, cut=True)
            else:
                c.circle(xx, y, 8, cut=True)
                c.circle(xx + 9, y - 6, 5, dye=GREEN)
                c.circle(xx + 13, y + 3, 3, cut=True)
    # the wrist's joint: a knot of cord through both pieces
    c.circle(586, 112, 18, dye=NATURAL)
    c.circle(586, 112, 5, cut=True)
    return c.finish(seed)


def finger(c, base, angle, length, width):
    x, y = base
    pts = []
    for k in range(9):
        t = k / 8
        px = x + math.cos(angle) * length * t
        py = y + math.sin(angle) * length * t
        pts.append((px, py))
    for (ax, ay), (bx, by) in pairwise(pts):
        c.line((ax, ay), (bx, by), width, dye=NATURAL)
    # a crease cut across each knuckle
    for t in (0.42, 0.72):
        px = x + math.cos(angle) * length * t
        py = y + math.sin(angle) * length * t
        nx, ny = -math.sin(angle) * width * 0.28, math.cos(angle) * width * 0.28
        c.line((px - nx, py - ny), (px + nx, py + ny), 2.2, cut=True)


def hand(closed: bool, seed: int) -> np.ndarray:
    """The hand, wrist at (24, 152), reaching right; closed, its fingers curled round to grip a disc's edge."""
    c = Canvas(304, 304)
    c.poly([(10, 128), (60, 112), (150, 104), (186, 126), (190, 178), (150, 200), (60, 196), (10, 176)],
           dye=NATURAL)
    c.circle(24, 152, 18, dye=NATURAL)
    c.circle(24, 152, 5, cut=True)
    # the palm's lines cut through
    c.line((80, 150), (150, 136), 2.6, cut=True)
    c.line((84, 170), (140, 172), 2.2, cut=True)
    if closed:
        for k, y in enumerate((120, 142, 164, 186)):
            finger(c, (176, y), 0.5 - 0.08 * k, 58 - 6 * k, 22)
            finger(c, (226 - 6 * k, y + 26), 2.4, 30, 20)
        finger(c, (120, 112), -1.0, 52, 22)
    else:
        for k, y in enumerate((116, 138, 162, 186)):
            finger(c, (178, y), -0.22 + 0.15 * k, 98 - 10 * abs(k - 1.2), 21)
        finger(c, (124, 108), -1.15, 82, 23)
    return c.finish(seed)


# the lamp's four spouts, as angles on its sheet (degrees, y down), in the order their wicks are lit: they point
# out to either side in pairs half a turn apart, so the lamp reads the same from both chairs
SPOUTS = (-18.0, 162.0, 18.0, 198.0)
SPOUT_TIP = 118.0


def lamp(seed: int) -> np.ndarray:
    """An oil lamp seen from above, as it stands on the table: a lotus dish, its petals red, its body green, the oil
    in the middle, and four spouts out of its lip, two to each side, for the wicks whose flames are the toy's
    strength. Round, so it reads either way up; its flames lean out to the sides, never hang."""
    c = Canvas(304, 304)
    cx = cy = 152
    for k in range(4):
        a = math.radians(SPOUTS[k])
        ux, uy = math.cos(a), math.sin(a)
        nx, ny = -uy, ux
        r0, r1 = 74, SPOUT_TIP
        c.poly([(cx + ux * r0 + nx * 16, cy + uy * r0 + ny * 16), (cx + ux * r1 + nx * 7, cy + uy * r1 + ny * 7),
                (cx + ux * r1 - nx * 7, cy + uy * r1 - ny * 7), (cx + ux * r0 - nx * 16, cy + uy * r0 - ny * 16)],
               dye=RED)
        c.circle(cx + ux * (r0 + 22), cy + uy * (r0 + 22), 3.4, cut=True)
    for k in range(10):
        a = 2 * math.pi * k / 10 + math.pi / 10
        px, py = cx + 66 * math.cos(a), cy + 66 * math.sin(a)
        c.circle(px, py, 24, dye=RED)
        c.circle(cx + 76 * math.cos(a), cy + 76 * math.sin(a), 4.2, cut=True)
    c.circle(cx, cy, 64, dye=GREEN)
    for k in range(16):
        a = 2 * math.pi * k / 16
        c.circle(cx + 54 * math.cos(a), cy + 54 * math.sin(a), 3.6, cut=True)
    c.circle(cx, cy, 42, dye=NATURAL)
    c.ring(cx, cy, 34, 2.6, cut=True)
    for j in range(5):
        b = 2 * math.pi * j / 5
        c.circle(cx + 12 * math.cos(b), cy + 12 * math.sin(b), 6, cut=True)
    c.circle(cx, cy, 4, cut=True)
    return c.finish(seed)


def rod(seed: int) -> np.ndarray:
    """A rod: a bamboo stick, opaque, its shadow soft because it stands off the screen."""
    c = Canvas(304, 32)
    c.line((10, 16), (294, 16), 7.0, dye=BLACK)
    return c.finish(seed)
