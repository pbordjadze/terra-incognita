"""What every piece of xiangqi's hide is carved with (build.py): the canvas a piece is cut on, at twice the sheet's
resolution, the hide's scraped thickness, the dyes, the characters and the bridges that hold their islands."""
import math
from collections import deque

import numpy as np
from PIL import Image, ImageDraw, ImageFont

W, H = 2048, 2464
SS = 2

# the light through the hide and its dyes (linear, 0 to 1)
HIDE = np.array([0.84, 0.60, 0.30])
RED = np.array([0.88, 0.16, 0.08])
GREEN = np.array([0.26, 0.60, 0.30])
BLACK = np.array([0.10, 0.085, 0.07])
NATURAL = np.array([1.0, 1.0, 1.0])

# the characters most sets carry: traditional ("even in mainland China", SOURCES.md), each side with its own
# character for every piece (Wikipedia's Xiangqi lists them), so a disc's side reads from its word as well
RED_CHARS = '帥仕相傌俥炮兵'
BLACK_CHARS = '將士象馬車砲卒'

CELL = 256
BOARD = (0, 512, 1440, 1600)
G = 150  # the board's spacing, px
MARGIN = 120


def blur(a: np.ndarray, rx: int, ry: int) -> np.ndarray:
    """A box blur, rx and ry px each way, by cumulative sums (edges held)."""
    out = a.astype(np.float64)
    for axis, r in ((1, rx), (0, ry)):
        if r <= 0:
            continue
        pad = [(0, 0), (0, 0)]
        pad[axis] = (r + 1, r)
        p = np.pad(out, pad, mode='edge')
        c = np.cumsum(p, axis=axis)
        hi = np.take(c, range(2 * r + 1, c.shape[axis]), axis=axis)
        lo = np.take(c, range(c.shape[axis] - 2 * r - 1), axis=axis)
        out = (hi - lo) / (2 * r + 1)
    return out


def scraped(h: int, w: int, seed: int, fibre_k: float = 0.035, blotch_k: float = 0.06) -> np.ndarray:
    """The hide's thickness after scraping: long fibres one way, blotches where the knife took less."""
    rng = np.random.default_rng(seed)
    fibre = blur(rng.standard_normal((h, w)), 18, 1)
    fibre /= fibre.std() + 1e-9
    blotch = blur(blur(rng.standard_normal((h, w)), 40, 40), 30, 30)
    blotch /= blotch.std() + 1e-9
    return 1.0 + fibre_k * fibre + blotch_k * blotch


class Canvas:
    """One piece being carved at SS times the sheet's resolution: where there is hide, and its dye."""

    def __init__(self, w: int, h: int, hide: np.ndarray | None = None, grain: tuple[float, float] = (0.035, 0.06)):
        self.w, self.h = w, h
        # how unevenly it was scraped: its fibres, its blotches
        self.grain = grain
        # the light through the bare hide: scraped thinner for a large piece (the board), it lets more through
        self.light = HIDE if hide is None else hide
        self.hide = Image.new('L', (w * SS, h * SS), 0)
        self.dye = Image.new('RGB', (w * SS, h * SS), (255, 255, 255))
        self.d_hide = ImageDraw.Draw(self.hide)
        self.d_dye = ImageDraw.Draw(self.dye)

    def s(self, pts):
        return [(x * SS, y * SS) for x, y in pts]

    def poly(self, pts, dye=None, cut=False):
        self.d_hide.polygon(self.s(pts), fill=0 if cut else 255)
        if dye is not None and not cut:
            self.d_dye.polygon(self.s(pts), fill=dye_rgb(dye))

    def circle(self, cx, cy, r, dye=None, cut=False):
        box = [(cx - r) * SS, (cy - r) * SS, (cx + r) * SS, (cy + r) * SS]
        self.d_hide.ellipse(box, fill=0 if cut else 255)
        if dye is not None and not cut:
            self.d_dye.ellipse(box, fill=dye_rgb(dye))

    def line(self, a, b, w, dye=None, cut=False):
        self.d_hide.line(self.s([a, b]), fill=0 if cut else 255, width=max(1, int(w * SS)))
        for p in (a, b):
            self.d_hide.ellipse([(p[0] - w / 2) * SS, (p[1] - w / 2) * SS, (p[0] + w / 2) * SS,
                                 (p[1] + w / 2) * SS], fill=0 if cut else 255)
        if dye is not None and not cut:
            self.d_dye.line(self.s([a, b]), fill=dye_rgb(dye), width=max(1, int(w * SS)))

    def ring(self, cx, cy, r, w, dye=None, cut=False):
        box = [(cx - r) * SS, (cy - r) * SS, (cx + r) * SS, (cy + r) * SS]
        self.d_hide.ellipse(box, outline=0 if cut else 255, width=max(1, int(w * SS)))
        if dye is not None and not cut:
            self.d_dye.ellipse(box, outline=dye_rgb(dye), width=max(1, int(w * SS)))

    def paste_mask(self, mask: Image.Image, at, cut=True, dye=None):
        """A mask (at SS resolution) cut out of the hide, or added to it."""
        if cut:
            self.hide.paste(0, (int(at[0] * SS), int(at[1] * SS)), mask)
        else:
            self.hide.paste(255, (int(at[0] * SS), int(at[1] * SS)), mask)
            if dye is not None:
                self.dye.paste(dye_rgb(dye), (int(at[0] * SS), int(at[1] * SS)), mask)

    def finish(self, seed: int) -> np.ndarray:
        """Brought down to the sheet: RGBA floats, the cut edges a little darker (the hide's edge)."""
        hide = self.hide.resize((self.w, self.h), Image.Resampling.BOX)
        dye = self.dye.resize((self.w, self.h), Image.Resampling.BOX)
        a = np.asarray(hide, dtype=np.float64) / 255.0
        d = np.asarray(dye, dtype=np.float64) / 255.0
        thick = scraped(self.h, self.w, seed, *self.grain)
        edge = np.clip(1.0 - blur(a, 2, 2), 0, 1) * (a > 0.02)
        light = self.light[None, None, :] * d / np.clip(thick[..., None], 0.7, 1.4) ** 2
        light *= (1.0 - 0.55 * np.clip(edge * 2.2, 0, 1))[..., None]
        # stored as the light let through where the texel is: the hide's where it covers, all where it is cut,
        # so the toy's mips average exactly what a softer shadow lets through
        t = 1.0 - a[..., None] * (1.0 - np.clip(light, 0, 1))
        return np.concatenate([t, a[..., None]], axis=2)


def dye_rgb(d: np.ndarray):
    return tuple(round(255 * float(c)) for c in d)


def glyph_mask(font: ImageFont.FreeTypeFont, ch: str, size: int, turn: bool = False) -> Image.Image:
    """The character as a mask, size x size px at SS, centred on its ink."""
    m = Image.new('L', (size, size), 0)
    d = ImageDraw.Draw(m)
    bb = d.textbbox((0, 0), ch, font=font)
    x = (size - (bb[2] - bb[0])) / 2 - bb[0]
    y = (size - (bb[3] - bb[1])) / 2 - bb[1]
    d.text((x, y), ch, font=font, fill=255)
    if turn:
        m = m.rotate(180)
    return m


def label(solid: np.ndarray):
    """The 4-connected pieces of a boolean image: a label for each pixel (0 for none) and their count."""
    lab = np.zeros(solid.shape, dtype=np.int32)
    n = 0
    h, w = solid.shape
    for y0, x0 in zip(*np.nonzero(solid)):
        if lab[y0, x0]:
            continue
        n += 1
        q = deque([(y0, x0)])
        lab[y0, x0] = n
        while q:
            y, x = q.popleft()
            for yy, xx in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                if 0 <= yy < h and 0 <= xx < w and solid[yy, xx] and not lab[yy, xx]:
                    lab[yy, xx] = n
                    q.append((yy, xx))
    return lab, n


def bridges(glyph: Image.Image, field: Image.Image, width: float) -> Image.Image:
    """Bridges for the hide a cut glyph would cut loose: for each island inside the field, the shortest straight
    way across the cut to the hide that holds, drawn into a mask (at the glyph's resolution)."""
    k = 4  # labelled at a quarter of the resolution, for speed
    g = np.asarray(glyph.resize((glyph.width // k, glyph.height // k)), dtype=np.uint8) > 127
    f = np.asarray(field.resize((field.width // k, field.height // k)), dtype=np.uint8) > 127
    hide = f & ~g
    lab, n = label(hide)
    out = Image.new('L', glyph.size, 0)
    if n <= 1:
        return out
    # the hide that holds touches the field's edge (where the field meets the rim)
    edge = f & ~np.roll(f, 1, 0) | f & ~np.roll(f, -1, 0) | f & ~np.roll(f, 1, 1) | f & ~np.roll(f, -1, 1)
    held = set(np.unique(lab[edge & hide])) - {0}
    d = ImageDraw.Draw(out)
    hgt, wid = lab.shape
    for i in range(1, n + 1):
        if i in held:
            continue
        ys, xs = np.nonzero(lab == i)
        if len(ys) < 3:
            continue
        cy, cx = ys.mean(), xs.mean()
        best = None
        for a in range(24):
            dx, dy = math.cos(a * math.pi / 12), math.sin(a * math.pi / 12)
            t, start = 0.0, None
            while True:
                t += 0.5
                x, y = int(cx + dx * t), int(cy + dy * t)
                if not (0 <= x < wid and 0 <= y < hgt) or not f[y, x]:
                    break
                if lab[y, x] == i:
                    start = None
                    continue
                if start is None:
                    start = (t, x, y)
                if hide[y, x] and lab[y, x] != i:
                    gap = t - start[0]
                    if best is None or gap < best[0]:
                        best = (gap, (cx + dx * (start[0] - 1), cy + dy * (start[0] - 1)), (x, y))
                    break
        if best is not None:
            (ax, ay), (bx, by) = best[1], best[2]
            d.line([(ax * k, ay * k), (bx * k, by * k)], fill=255, width=int(width))
    return out


