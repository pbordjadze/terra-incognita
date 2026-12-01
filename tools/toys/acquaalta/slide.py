#!/usr/bin/env python3
"""Acqua Alta's décor: Piazza San Marco at night as a painted magic-lantern glass, the fixed scenery Émile
Reynaud projected with a second lantern behind his moving figures (Théâtre Optique, 1892).

    python3 tools/toys/acquaalta/slide.py [--preview <png>]

Writes toys/acquaalta/data/slide.png. Never hand-edit it; rebuild.

Painted the way a lantern glass was: first the drawing in black (lamp black in varnish) on clear glass, its
lines wavering as a pen's do; then transparent colours laid into it with a brush, each a glaze that only
takes light away (Prussian blue, crimson lake, gamboge, burnt sienna, verdigris), pooled darker where a
wash dried at its edge and streaked along the stroke; the highest lights left as clear glass. So the PNG is
the glass's transmission: what fraction of the lantern's light each colour lets through (RGB, 0..1, as
decoded, without colour management). The toy multiplies it by its lantern.

The view: from the middle of the Piazza looking east, the Basilica across the far end, the Campanile on the
right, the Procuratie Vecchie's arcade down the left with the clock tower beyond, the Piazza's lamp posts lit,
a full moon (November 12, 2019 was full) in a sirocco's broken cloud. W x H below; the figures' band covers
the lower part (the toy's square), so the pavement here is what shows through and around the water.

The layout the toy relies on (fractions of W and H): the pavement's horizon at HORIZON, the Basilica's base at
BASE, the vanishing point at (VX, HORIZON). toys/acquaalta/src/scene.rs repeats them.
"""

import argparse
import itertools
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / "toys" / "acquaalta" / "data" / "slide.png"
W, H = 900, 1950
HORIZON = 0.551
BASE = 0.575
VX = 0.47
RNG = np.random.default_rng(1892)

# the glazes: transmission of a full-strength wash (what a glass laid with it passes)
PRUSSIAN = np.array([0.10, 0.22, 0.52])
ULTRA = np.array([0.16, 0.18, 0.55])
LAKE = np.array([0.70, 0.12, 0.22])
GAMBOGE = np.array([0.98, 0.78, 0.18])
SIENNA = np.array([0.70, 0.36, 0.16])
UMBER = np.array([0.42, 0.30, 0.20])
VERDIGRIS = np.array([0.22, 0.62, 0.50])
GREY = np.array([0.46, 0.46, 0.50])


def noise(shape: tuple[int, int], scale: float, seed: int) -> np.ndarray:
    """Smooth value noise, 0..1, features about `scale` pixels."""
    rng = np.random.default_rng(seed)
    gh, gw = int(shape[0] / scale) + 3, int(shape[1] / scale) + 3
    g = rng.random((gh, gw)).astype(np.float32)
    img = Image.fromarray((g * 255).astype(np.uint8)).resize(
        (int(gw * scale), int(gh * scale)), Image.Resampling.BICUBIC
    )
    return np.asarray(img, dtype=np.float32)[: shape[0], : shape[1]] / 255.0


_STREAKS: dict[tuple[int, int], np.ndarray] = {}


def streaks(shape: tuple[int, int], angle: float, seed: int) -> np.ndarray:
    """The brush's drag: noise stretched along `angle` (radians), 0..1 (made at half size, kept by angle and
    seed's last digit, so a painting of many glazes stays quick)."""
    key = (round(float(np.degrees(angle))), seed % 7)
    if key not in _STREAKS:
        big = max(shape)
        n = noise((big // 3, big // 40), 1.5, key[1] + 1000)
        img = Image.fromarray((n * 255).astype(np.uint8)).resize(
            (big, big), Image.Resampling.BILINEAR
        )
        img = img.rotate(np.degrees(angle), resample=Image.Resampling.BILINEAR)
        img = img.resize((big * 2, big * 2), Image.Resampling.BILINEAR)
        a = np.asarray(img, dtype=np.float32) / 255.0
        y0, x0 = (2 * big - shape[0]) // 2, (2 * big - shape[1]) // 2
        _STREAKS[key] = a[y0 : y0 + shape[0], x0 : x0 + shape[1]]
    return _STREAKS[key]


class Glass:
    """The plate: its transmission, glazed and drawn on in turn."""

    def __init__(self) -> None:
        self.t = np.ones((H, W, 3), dtype=np.float32)
        self.paper = noise((H, W), 2.0, 7)

    def mask(self, poly: list[tuple[float, float]], blur: float = 0.8) -> np.ndarray:
        m = Image.new("L", (W, H), 0)
        ImageDraw.Draw(m).polygon([(x, y) for x, y in poly], fill=255)
        if blur > 0:
            m = m.filter(ImageFilter.GaussianBlur(blur))
        return np.asarray(m, dtype=np.float32) / 255.0

    def glaze(
        self,
        m: np.ndarray,
        color: np.ndarray,
        strength: float,
        seed: int,
        angle: float = 0.3,
        pool: float = 0.5,
        streak: float = 0.35,
    ) -> None:
        """A transparent wash into mask `m`: the glass keeps what the glaze passes. Its edge pools darker
        (the wash dries there first) and it streaks along the stroke."""
        if m.max() <= 0:
            return
        edge = (
            np.clip(
                m
                - np.asarray(
                    Image.fromarray((m * 255).astype(np.uint8)).filter(
                        ImageFilter.GaussianBlur(5)
                    ),
                    dtype=np.float32,
                )
                / 255.0,
                0,
                1,
            )
            * 2.5
        )
        s = streaks((H, W), angle, seed)
        k = strength * (1.0 - streak + streak * 2.0 * s) * (1.0 + pool * edge)
        k = np.clip(k * m, 0, 1.4)[..., None]
        self.t *= np.power(color[None, None, :], k)

    def lighten(self, m: np.ndarray, amount: float) -> None:
        """Glass scraped clear (the highest lights)."""
        self.t += (1.0 - self.t) * np.clip(m * amount, 0, 1)[..., None]

    def ink(
        self,
        pts: list[tuple[float, float]],
        width: float,
        seed: int,
        alpha: float = 0.92,
        closed: bool = False,
    ) -> None:
        """A pen line in lamp black, wavering a little, its weight swelling and thinning."""
        rng = np.random.default_rng(seed)
        m = Image.new("L", (W * 2, H * 2), 0)
        d = ImageDraw.Draw(m)
        p = list(pts) + ([pts[0]] if closed else [])
        for (x0, y0), (x1, y1) in itertools.pairwise(p):
            n = max(2, int(np.hypot(x1 - x0, y1 - y0) / 6))
            last = None
            for i in range(n + 1):
                f = i / n
                x = x0 + (x1 - x0) * f + rng.normal(0, 0.35)
                y = y0 + (y1 - y0) * f + rng.normal(0, 0.35)
                if last is not None:
                    w = max(1, int(2 * width * (0.7 + 0.6 * rng.random())))
                    d.line([last, (2 * x, 2 * y)], fill=255, width=w)
                last = (2 * x, 2 * y)
        a = (
            np.asarray(m.resize((W, H), Image.Resampling.LANCZOS), dtype=np.float32)
            / 255.0
        )
        self.t *= (1.0 - alpha * a)[..., None]

    def black(self, m: np.ndarray, alpha: float = 0.97) -> None:
        self.t *= (1.0 - alpha * np.clip(m, 0, 1))[..., None]


def X(f: float) -> float:
    return f * W


def Y(f: float) -> float:
    return f * H


def sky(g: Glass) -> None:
    """Prussian blue laid in long horizontal strokes, deepest at the top; a sirocco's broken cloud, warm
    underneath from the city; the full moon scraped clear and haloed in gamboge."""
    yy = np.linspace(0, 1, H, dtype=np.float32)[:, None] * np.ones(
        (1, W), dtype=np.float32
    )
    xx = np.arange(W, dtype=np.float32)[None, :] * np.ones((H, 1), dtype=np.float32)
    whole = np.clip((BASE + 0.004 - yy) * H / 3, 0, 1)
    g.glaze(
        whole * (1.2 - 0.75 * yy / HORIZON),
        PRUSSIAN,
        1.0,
        11,
        # laid in broad diagonal strokes: level ones would read on the screen as a video's scan lines
        angle=0.6,
        pool=0.0,
        streak=0.08,
    )
    g.glaze(
        whole * np.clip(1.0 - yy / 0.35, 0, 1),
        ULTRA,
        0.45,
        12,
        angle=-0.5,
        pool=0.0,
        streak=0.07,
    )
    mx, my, mr = X(0.27), Y(0.125), X(0.05)
    r = np.hypot(xx - mx, yy * H - my)
    halo = np.exp(-((r - mr) / X(0.14)).clip(0)) * whole
    g.lighten(halo, 0.5)
    g.glaze(halo, GAMBOGE, 0.45, 13, pool=0.0, streak=0.05)
    disc = np.clip((mr - r) / 2.0, 0, 1)
    g.lighten(disc, 0.97)
    g.glaze(
        disc * (0.25 + 0.5 * noise((H, W), 7.0, 14)),
        UMBER,
        0.22,
        15,
        pool=0.0,
        streak=0.0,
    )
    # the cloud: soft banks drawn up from the south-east, their undersides lit warm by the city
    fbm = (
        noise((H, W), 120.0, 16) * 0.55
        + noise((H, W), 40.0, 17) * 0.3
        + noise((H, W), 12.0, 27) * 0.15
    )
    bank = (
        np.exp(-(((yy - 0.20) / 0.06) ** 2)) * 0.9
        + np.exp(-(((yy - 0.355) / 0.05) ** 2))
        + 0.5 * np.exp(-(((yy - 0.06) / 0.04) ** 2))
    )
    slope = 0.08 * (xx / W - 0.5)
    c = np.clip((fbm * bank + slope - 0.36) * 5.0, 0, 1) * whole
    c = (
        np.asarray(
            Image.fromarray((c * 255).astype(np.uint8)).filter(
                ImageFilter.GaussianBlur(2.5)
            ),
            dtype=np.float32,
        )
        / 255.0
    )
    g.glaze(c, GREY, 0.9, 18, angle=-0.08, pool=0.7, streak=0.3)
    g.glaze(c, ULTRA, 0.35, 28, angle=-0.08, pool=0.0)
    under = np.clip(c - np.roll(c, -9, axis=0), 0, 1) * np.clip((yy - 0.15) / 0.2, 0, 1)
    g.lighten(under, 0.45)
    g.glaze(under, SIENNA, 0.6, 19, angle=-0.05)
    moonlit = np.clip(c - np.roll(c, 7, axis=0), 0, 1) * np.exp(
        -((r - mr) / X(0.3)).clip(0)
    )
    g.lighten(moonlit, 0.8)
    stars = (
        (noise((H, W), 1.0, 29) > 0.985) * whole * (1 - c) * (yy < 0.3) * (r > X(0.25))
    )
    g.lighten(stars.astype(np.float32), 0.6)


def domes(g: Glass) -> None:
    """The Basilica's five domes and their lanterns, lead-grey, lit from the Piazza below."""
    for cx, w, top, base in [
        (0.45, 0.20, 0.300, 0.400),
        (0.24, 0.13, 0.345, 0.415),
        (0.66, 0.13, 0.345, 0.415),
        (0.45, 0.12, 0.360, 0.41),
        (0.33, 0.09, 0.372, 0.42),
    ]:
        n = 40
        pts = []
        for i in range(n + 1):
            a = np.pi * i / n
            x = X(cx) - np.cos(a) * X(w) / 2
            y = (
                Y(base)
                - np.sin(a) ** 0.8 * Y(base - top)
                - Y(0.004) * np.sin(a * 2) ** 2
            )
            pts.append((x, y))
        drum = [
            (X(cx + w / 2), Y(base)),
            (X(cx + w / 2), Y(base + 0.03)),
            (X(cx - w / 2), Y(base + 0.03)),
            (X(cx - w / 2), Y(base)),
        ]
        m = g.mask(pts + drum[:1] + drum[1:3] + drum[3:])
        g.glaze(m, GREY, 0.55, int(cx * 1000), angle=1.2, pool=0.9)
        g.glaze(m, PRUSSIAN, 0.25, int(cx * 1001), angle=1.2, pool=0.0)
        lit = np.clip((np.arange(W)[None, :] - X(cx - w / 2)) / X(w), 0, 1) * np.ones(
            (H, 1)
        )
        g.lighten(m * (1.0 - lit) * 0.5, 0.5)
        g.glaze(
            m * np.clip((np.arange(H)[:, None] - Y(top)) / Y(base - top), 0, 1),
            SIENNA,
            0.4,
            3,
        )
        for k in range(1, 6):
            f = k / 6
            rib = [
                (X(cx), Y(top)),
                (X(cx) - np.cos(np.pi * f) * X(w) / 2 * 0.95, Y(base)),
            ]
            g.ink(rib, 0.6, int(cx * 800) + k, alpha=0.35)
        g.ink(pts, 1.1, int(cx * 900))
        lx, lt = X(cx), Y(top - 0.03)
        lantern = [
            (lx - X(0.012), Y(top) + 3),
            (lx - X(0.010), lt + 18),
            (lx, lt),
            (lx + X(0.010), lt + 18),
            (lx + X(0.012), Y(top) + 3),
        ]
        g.glaze(g.mask(lantern), GREY, 0.8, 5)
        g.ink(lantern, 0.9, int(cx * 700))
        g.ink([(lx, lt), (lx, lt - 26)], 1.0, 9)
        g.ink([(lx - 6, lt - 16), (lx + 6, lt - 16)], 0.9, 10)
        for k in range(6):
            wx = X(cx - w * 0.4 + w * 0.8 * k / 5)
            g.black(
                g.mask(
                    [
                        (wx - 3, Y(base) + 10),
                        (wx + 3, Y(base) + 10),
                        (wx + 3, Y(base) + 34),
                        (wx - 3, Y(base) + 34),
                    ]
                ),
                0.6,
            )


def facade(g: Glass) -> None:
    """The west front: five portals below with gold mosaics in their lunettes, the loggia and the four
    horses, the upper arches crowned in ogees and pinnacles; marble washed in sienna and crimson lake,
    lit by the lamps."""
    left, right, top, base = 0.03, 0.87, 0.415, BASE
    m = g.mask(
        [(X(left), Y(top)), (X(right), Y(top)), (X(right), Y(base)), (X(left), Y(base))]
    )
    g.glaze(m, SIENNA, 0.55, 21, angle=1.5, pool=0.4)
    g.glaze(m * noise((H, W), 30.0, 22), LAKE, 0.35, 23, angle=1.5)
    loggia = 0.475
    g.ink([(X(left), Y(loggia)), (X(right), Y(loggia))], 1.4, 24)
    g.ink([(X(left), Y(loggia + 0.006)), (X(right), Y(loggia + 0.006))], 0.8, 25)
    # five portals, the middle one wider and taller
    spans = [(0.05, 0.19), (0.20, 0.33), (0.34, 0.56), (0.57, 0.70), (0.71, 0.85)]
    for i, (a, b) in enumerate(spans):
        tall = 0.49 if i == 2 else 0.505
        arch = arch_pts(X(a), X(b), Y(tall), Y(base))
        g.black(g.mask(arch), 0.55)
        lun = arch_pts(X(a) + 10, X(b) - 10, Y(tall) + 8, Y(tall + 0.03))
        lm = g.mask(lun)
        g.lighten(lm, 0.5)
        g.glaze(lm, GAMBOGE, 1.0, 30 + i, angle=0.8, pool=1.2)
        g.glaze(lm * noise((H, W), 14.0, 40 + i), SIENNA, 0.35, 50 + i)
        g.ink(arch, 1.5, 60 + i)
        g.ink(lun, 0.9, 70 + i)
        door = [
            (X(a) + 18, Y(base)),
            (X(a) + 18, Y(tall + 0.04)),
            (X(b) - 18, Y(tall + 0.04)),
            (X(b) - 18, Y(base)),
        ]
        g.glaze(g.mask(door), UMBER, 1.2, 80 + i)
        for k in range(4):
            cx = X(a) + 6 + k * 4
            g.ink([(cx, Y(tall + 0.01)), (cx, Y(base))], 0.7, 90 + 10 * i + k)
            cx = X(b) - 6 - k * 4
            g.ink([(cx, Y(tall + 0.01)), (cx, Y(base))], 0.7, 95 + 10 * i + k)
    upper(g, left, right, top, loggia)
    horses(g)


def arch_pts(
    x0: float, x1: float, ytop: float, ybase: float, ogee: bool = False
) -> list:
    cx, r = (x0 + x1) / 2, (x1 - x0) / 2
    pts = [(x0, ybase)]
    for i in range(25):
        a = np.pi * i / 24
        pts.append((cx - np.cos(a) * r, ytop + r * 0.9 - np.sin(a) * r * 0.9))
    if ogee:
        pts.insert(13, (cx, ytop - r * 0.7))
    pts.append((x1, ybase))
    return pts


def upper(g: Glass, left: float, right: float, top: float, loggia: float) -> None:
    """The upper arches: the great window in the middle, gold mosaics in the others, ogee crowns,
    pinnacles with saints."""
    spans = [(0.05, 0.19), (0.20, 0.33), (0.34, 0.56), (0.57, 0.70), (0.71, 0.85)]
    for i, (a, b) in enumerate(spans):
        arch = arch_pts(X(a), X(b), Y(top + 0.012), Y(loggia), ogee=True)
        am = g.mask(arch)
        if i == 2:
            g.black(am, 0.5)
            g.glaze(am, PRUSSIAN, 0.5, 100)
            for k in range(1, 6):
                xk = X(a) + (X(b) - X(a)) * k / 6
                g.ink([(xk, Y(top + 0.03)), (xk, Y(loggia))], 0.8, 101 + k)
        else:
            g.lighten(am, 0.45)
            g.glaze(am, GAMBOGE, 0.9, 110 + i, angle=0.6, pool=1.0)
            g.glaze(am * noise((H, W), 16.0, 120 + i), LAKE, 0.3, 130 + i)
        g.ink(arch, 1.4, 140 + i)
        crown = [
            (X(a) - 4, Y(top + 0.02)),
            ((X(a) + X(b)) / 2, Y(top - 0.018)),
            (X(b) + 4, Y(top + 0.02)),
        ]
        g.ink(crown, 1.2, 150 + i)
        for px in (X(a) - 6, X(b) + 6):
            pin = [
                (px - 5, Y(top + 0.02)),
                (px, Y(top - 0.025)),
                (px + 5, Y(top + 0.02)),
            ]
            g.glaze(g.mask(pin), UMBER, 0.8, 160)
            g.ink(pin, 0.9, int(px))


def horses(g: Glass) -> None:
    """The four bronze horses on the loggia over the middle portal: small dark shapes with gilt glints."""
    for k in range(4):
        x = X(0.385 + k * 0.045)
        y = Y(0.468)
        body = [
            (x - 12, y),
            (x - 10, y - 12),
            (x + 6, y - 14),
            (x + 12, y - 26),
            (x + 17, y - 22),
            (x + 13, y - 10),
            (x + 12, y + 2),
            (x + 9, y + 12),
            (x + 6, y + 2),
            (x - 6, y + 2),
            (x - 9, y + 12),
            (x - 12, y + 2),
        ]
        bm = g.mask(body)
        g.glaze(bm, UMBER, 1.6, 170 + k)
        g.lighten(bm * (noise((H, W), 2.0, 180 + k) > 0.8), 0.6)
        g.ink(body, 0.8, 190 + k, closed=True)


def campanile(g: Glass) -> None:
    """The bell tower: brick shaft with its pilaster strips, the white belfry loggia with four arches, the
    attic with the lion, the verdigris spire and the golden angel."""
    x0, x1, base = 0.755, 0.925, 0.598
    shaft_top, bell_top, attic_top, spire_top = 0.215, 0.165, 0.13, 0.035
    shaft = [
        (X(x0), Y(base)),
        (X(x0), Y(shaft_top)),
        (X(x1), Y(shaft_top)),
        (X(x1), Y(base)),
    ]
    sm = g.mask(shaft)
    g.glaze(sm, SIENNA, 1.15, 200, angle=1.57, pool=0.5)
    g.glaze(sm, LAKE, 0.35, 201, angle=1.57)
    lit = sm * np.clip((np.arange(H)[:, None] - Y(0.3)) / Y(0.3), 0, 1)
    g.lighten(lit * 0.5, 0.35)
    for f in (0.2, 0.4, 0.6, 0.8):
        xk = X(x0 + (x1 - x0) * f)
        g.ink(
            [(xk, Y(shaft_top + 0.01)), (xk, Y(base - 0.002))],
            0.7,
            int(200 + f * 10),
            alpha=0.6,
        )
    g.ink(shaft, 1.5, 210)
    bell = [
        (X(x0 - 0.005), Y(shaft_top)),
        (X(x0 - 0.005), Y(bell_top)),
        (X(x1 + 0.005), Y(bell_top)),
        (X(x1 + 0.005), Y(shaft_top)),
    ]
    bm = g.mask(bell)
    g.lighten(bm, 0.2)
    g.glaze(bm, GAMBOGE, 0.25, 211)
    for k in range(4):
        a = x0 + (x1 - x0) * (0.06 + k * 0.235)
        b = a + (x1 - x0) * 0.17
        arch = arch_pts(X(a), X(b), Y(bell_top + 0.008), Y(shaft_top - 0.004))
        g.black(g.mask(arch), 0.8)
        g.ink(arch, 1.0, 212 + k)
    g.ink(bell, 1.3, 220)
    attic = [
        (X(x0), Y(bell_top)),
        (X(x0), Y(attic_top)),
        (X(x1), Y(attic_top)),
        (X(x1), Y(bell_top)),
    ]
    g.glaze(g.mask(attic), SIENNA, 0.7, 221, angle=1.57)
    g.ink(attic, 1.3, 222)
    spire = [
        (X(x0 - 0.004), Y(attic_top)),
        ((X(x0) + X(x1)) / 2, Y(spire_top)),
        (X(x1 + 0.004), Y(attic_top)),
    ]
    sp = g.mask(spire)
    g.glaze(sp, VERDIGRIS, 1.1, 223, angle=1.2, pool=0.8)
    g.lighten(sp * np.clip((np.arange(W)[None, :] - X(0.79)) / X(0.1), 0, 1) * 0.0, 0.0)
    g.ink(spire, 1.3, 224)
    ax, ay = (X(x0) + X(x1)) / 2, Y(spire_top)
    angel = [
        (ax - 4, ay),
        (ax - 3, ay - 22),
        (ax, ay - 30),
        (ax + 3, ay - 22),
        (ax + 12, ay - 26),
        (ax + 4, ay - 14),
        (ax + 4, ay),
    ]
    am = g.mask(angel)
    g.lighten(am, 0.8)
    g.glaze(am, GAMBOGE, 1.0, 225)
    g.ink(angel, 0.8, 226, closed=True)
    loggetta(g, x0, x1, base)


def loggetta(g: Glass, x0: float, x1: float, base: float) -> None:
    """Sansovino's Loggetta at the tower's foot: three small arches in red and white."""
    top = base - 0.035
    lm = g.mask(
        [
            (X(x0 - 0.02), Y(base)),
            (X(x0 - 0.02), Y(top)),
            (X(x1 + 0.02), Y(top)),
            (X(x1 + 0.02), Y(base)),
        ]
    )
    g.glaze(lm, LAKE, 0.6, 230)
    for k in range(3):
        a = x0 - 0.01 + k * (x1 - x0 + 0.02) / 3 + 0.006
        b = a + (x1 - x0 + 0.02) / 3 - 0.012
        arch = arch_pts(X(a), X(b), Y(top + 0.008), Y(base))
        g.black(g.mask(arch), 0.75)
        g.ink(arch, 0.9, 231 + k)
    g.ink([(X(x0 - 0.02), Y(top)), (X(x1 + 0.02), Y(top))], 1.2, 235)


def procuratie(g: Glass) -> None:
    """The Procuratie Vecchie down the left, receding to the vanishing point: two storeys of arches over
    the arcade, the cafés' lights warm under it."""
    vx, vy = X(VX), Y(HORIZON)
    near_x, far_x = 0.0, X(0.05)

    def at(x: float, y_near: float) -> float:
        # a height on the near edge carried along the wall toward the vanishing point
        return y_near + (vy - y_near) * (x - near_x) / (vx - near_x)

    top, cornice, mid, arcade, foot = Y(0.30), Y(0.33), Y(0.47), Y(0.58), Y(0.75)
    wall = [
        (near_x, top),
        (far_x, at(far_x, top)),
        (far_x, at(far_x, foot)),
        (near_x, foot),
    ]
    wm = g.mask(wall)
    g.lighten(wm, 0.15)
    g.glaze(wm, SIENNA, 0.35, 240, angle=0.6)
    g.glaze(wm, GAMBOGE, 0.25, 241, angle=0.6)
    n = 4
    for k in range(n):
        xa, xb = far_x * (k + 0.12) / n, far_x * (k + 0.88) / n
        for ya, yb, warm in [
            (arcade, foot, True),
            (mid, Y(0.54), False),
            (cornice + 8, Y(0.43), False),
        ]:
            q = [(xa, at(xa, yb)), (xa, at(xa, ya)), (xb, at(xb, ya)), (xb, at(xb, yb))]
            qm = g.mask(q)
            if warm:
                g.lighten(qm, 0.7)
                g.glaze(qm, GAMBOGE, 0.9, 250 + k, pool=1.0)
            else:
                g.glaze(qm, UMBER, 1.4, 260 + k)
            g.ink(q, 0.8, 270 + k, closed=True)
    for yk in (top, cornice, mid, arcade):
        g.ink([(near_x, yk), (far_x, at(far_x, yk))], 1.1, int(yk))
    g.ink([wall[1], wall[2]], 1.0, 281)


def tower(g: Glass) -> None:
    """The Torre dell'Orologio beyond the Procuratie, its blue and gold clock face."""
    x0, x1, top = 0.0, 0.05, 0.43
    t = [(X(x0), Y(BASE)), (X(x0), Y(top)), (X(x1), Y(top)), (X(x1), Y(BASE))]
    g.glaze(g.mask(t), SIENNA, 0.5, 290)
    g.ink(t, 1.2, 291)
    cx, cy, r = X(0.025), Y(0.465), X(0.018)
    yy, xx = np.mgrid[0:H, 0:W]
    dm = np.clip((r - np.hypot(xx - cx, yy - cy)) / 1.5, 0, 1).astype(np.float32)
    g.glaze(dm, ULTRA, 1.0, 292)
    ring = np.clip((2.5 - np.abs(np.hypot(xx - cx, yy - cy) - r)) / 1.5, 0, 1).astype(
        np.float32
    )
    g.lighten(ring, 0.6)
    g.glaze(ring, GAMBOGE, 1.0, 293)


def pavement(g: Glass) -> None:
    """The Piazza's paving: dark trachyte flags in a wash of umber and Prussian blue, laid with the white
    Istrian stone bands in their pattern (strips running toward the Basilica, crossed by rows), drawn in
    perspective to the vanishing point; wet, so the lamps glint in it."""
    vx, vy = X(VX), Y(HORIZON)
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
    below = np.clip((yy - Y(BASE) + 2) / 3, 0, 1)
    g.glaze(below, UMBER, 0.8, 300, angle=0.0, pool=0.0, streak=0.15)
    g.glaze(below, PRUSSIAN, 0.5, 301, angle=0.0, pool=0.0, streak=0.15)
    depth = np.maximum(yy - vy, 4.0)
    gx = (xx - vx) / depth * 1.6  # metres across, the eye 1.6 m up
    gz = 1.6 * H * 0.9 / depth  # metres ahead
    # a line's half width in metres that stays near a pixel wide at any distance, but no finer than real
    wx = np.maximum(0.16, 0.7 * gz / (H * 0.9) * 1.0)
    strip = np.abs(((gx + 300.0) % 7.5) - 3.75) < wx * 1.2
    row = np.abs(((gz + 300.0) % 7.5) - 3.75) < np.maximum(
        0.16, 0.9 * gz * gz / (1.6 * H * 0.9)
    )
    lines = np.clip(strip * 1.0 + row * 0.8, 0, 1) * below
    soften = (
        np.asarray(
            Image.fromarray((lines * 255).astype(np.uint8)).filter(
                ImageFilter.GaussianBlur(0.8)
            ),
            dtype=np.float32,
        )
        / 255.0
    )
    # strongest in the middle distance: near the foot of the glass a strip would read as a bar across it
    near = np.clip(1.7 - depth / 450.0, 0.0, 1.0)
    g.lighten(soften * np.clip(depth / 250.0, 0.2, 1.0) * near, 0.5)
    flags = noise((H, W), 10.0, 302) * noise((H, W), 3.0, 306)
    g.glaze(below * np.clip((flags - 0.3) * 3, 0, 1), UMBER, 0.25, 303, pool=0.0)
    glint = np.zeros((H, W), dtype=np.float32)
    for lx in (X(0.13), X(0.6), X(0.97)):
        glint += (
            np.exp(-(((xx - lx) / 12.0) ** 2)) * np.exp(-((yy - vy) / 300.0)) * below
        )
    g.lighten(glint * (0.5 + 0.5 * streaks((H, W), 1.57, 304)), 0.4)
    g.glaze(glint, GAMBOGE, 0.6, 305)
    # the flags' joints, drawn only where they are big enough to draw
    jx = np.abs(((gx * 2.0 + 300.0) % 1.0) - 0.5) < np.maximum(
        0.02, 0.5 / np.maximum(depth, 1) * 3
    )
    jz = np.abs(((gz * 1.4 + 300.0) % 1.0) - 0.5) < 0.04
    near = np.clip((depth - 260.0) / 300.0, 0, 1)
    g.black((jx | jz) * near * below * 0.35, 0.6)


def lamps(g: Glass) -> None:
    """The Piazza's cast-iron lamp posts, each a cluster of lanterns, lit: glass scraped clear, glazed
    gamboge, a halo laid round."""
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
    for lx, top, foot, s in [
        (0.13, 0.47, 0.64, 1.0),
        (0.60, 0.52, 0.605, 0.55),
        (0.97, 0.44, 0.67, 1.2),
    ]:
        x = X(lx)
        g.ink([(x, Y(top)), (x, Y(foot))], 2.2 * s, int(lx * 1000))
        g.ink([(x - 14 * s, Y(foot)), (x + 14 * s, Y(foot))], 2.0 * s, int(lx * 1001))
        for dx in (-16 * s, 0.0, 16 * s):
            cy = Y(top) - (10 * s if dx == 0 else 0)
            q = [
                (x + dx - 6 * s, cy - 12 * s),
                (x + dx + 6 * s, cy - 12 * s),
                (x + dx + 4 * s, cy + 8 * s),
                (x + dx - 4 * s, cy + 8 * s),
            ]
            qm = g.mask(q)
            g.lighten(qm, 1.0)
            g.glaze(qm, GAMBOGE, 0.35, 310)
            g.ink(q, 0.9, int(lx * 999 + dx), closed=True)
            halo = np.exp(-np.hypot(xx - x - dx, yy - cy) / (26.0 * s))
            g.lighten(halo * 0.8, 0.6)
            g.glaze(halo, GAMBOGE, 0.6, 311, pool=0.0)
        g.ink([(x - 16 * s, Y(top)), (x + 16 * s, Y(top))], 1.4 * s, int(lx * 1002))


def paint() -> np.ndarray:
    g = Glass()
    sky(g)
    domes(g)
    facade(g)
    tower(g)
    procuratie(g)
    pavement(g)
    campanile(g)
    lamps(g)
    # the glass itself: a faint unevenness of the varnish
    g.t *= (0.94 + 0.06 * g.paper)[..., None]
    return np.clip(g.t, 0, 1)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--preview", type=Path)
    args = ap.parse_args()
    t = paint()
    img = Image.fromarray((t * 255 + 0.5).astype(np.uint8), "RGB")
    OUT.parent.mkdir(parents=True, exist_ok=True)
    img.save(OUT, optimize=True)
    print(f"{OUT.relative_to(ROOT)}: {W}x{H}, {OUT.stat().st_size / 1e6:.2f} MB")
    if args.preview:
        img.save(args.preview)


if __name__ == "__main__":
    main()
