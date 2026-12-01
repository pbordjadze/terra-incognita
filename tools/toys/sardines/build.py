#!/usr/bin/env python3
"""The Sardine Run's figures: every cut-out the toy moves, cut once here as Lotte Reiniger cut hers once with
scissors from black card (each limb a separate piece, joined at a hinge), and laid out on one sheet.

    python3 tools/toys/sardines/build.py [--preview <png>]

Writes toys/sardines/data/figures.png and toys/sardines/data/figures.json. Never hand-edit them; rebuild.

figures.png, one channel (L8), 1024 x 1024: each piece's card, cut at 4x and brought down, then softened by
about a texel, so the toy reads 0.5 as the cut's edge at any size (a crisp edge from a soft sheet). Holes cut
through a piece (an eye, a dolphin's hourglass, the slits between a gannet's flight feathers) are 0, where the
light under the glass comes through.

figures.json: for each piece by name, its rectangle on the sheet (px: x, y, w, h) and the same rectangle in
metres about the piece's hinge (x0, y0, x1, y1; x forward along the animal, y up), and, for a piece that carries
another, where that one's hinge sits on it (metres).

The sizes are the animals' (SOURCES.md): a sardine 0.2 m (SANBI: close to 25 cm standard length), a long-beaked
common dolphin 2.2 m (1.9 to 2.5 m), a Cape gannet 0.9 m long with a 1.8 m span (African Birdlife), a bronze
whaler 2.6 m (to about 2.95 m, Florida Museum). The outlines are drawn here, by eye, from the animals' shapes.
"""
import argparse
import json
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / 'toys' / 'sardines' / 'data'
SHEET = 1024
SS = 4  # cut at four times the sheet's resolution


def smooth(pts, n=6, closed=True):
    """A Catmull-Rom curve through the points; a point given as (x, y, 'k') stays a sharp corner (a fin's tip)."""
    out = []
    m = len(pts)
    rng = range(m) if closed else range(m - 1)
    for i in rng:
        p0, p1, p2, p3 = (pts[(i + k) % m] for k in (-1, 0, 1, 2))
        if len(p1) > 2 or len(p2) > 2:
            # a corner on either end: a straight cut between them
            out.append(p1[:2])
            continue
        for s in range(n):
            t = s / n
            t2, t3 = t * t, t * t * t
            out.append(tuple(0.5 * (2 * p1[j] + (-p0[j] + p2[j]) * t + (2 * p0[j] - 5 * p1[j] + 4 * p2[j] - p3[j]) * t2
                                    + (-p0[j] + 3 * p1[j] - 3 * p2[j] + p3[j]) * t3) for j in range(2)))
    return out


def ellipse(cx, cy, rx, ry, n=24, a0=0.0):
    return [(cx + rx * math.cos(a0 + 2 * math.pi * k / n), cy + ry * math.sin(a0 + 2 * math.pi * k / n)) for k in range(n)]


def slit(a, b, w):
    """A thin cut between two points, w wide (a scissor's snip)."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    d = math.hypot(dx, dy) or 1.0
    nx, ny = -dy / d * w / 2, dx / d * w / 2
    return [(a[0] + nx, a[1] + ny), (b[0] + nx, b[1] + ny), (b[0] - nx, b[1] - ny), (a[0] - nx, a[1] - ny)]


def arc_slit(cx, cy, r, a0, a1, w, n=10):
    """A curved cut: a band along an arc."""
    outer = [(cx + (r + w / 2) * math.cos(a0 + (a1 - a0) * k / n), cy + (r + w / 2) * math.sin(a0 + (a1 - a0) * k / n))
             for k in range(n + 1)]
    inner = [(cx + (r - w / 2) * math.cos(a0 + (a1 - a0) * k / n), cy + (r - w / 2) * math.sin(a0 + (a1 - a0) * k / n))
             for k in range(n + 1)]
    return outer + inner[::-1]


# Each piece: its card (polygons), its holes (polygons cut out after), its hinge at (0, 0), metres; x forward, y up.
def sardine():
    body = smooth([(0.0, 0.012), (0.04, 0.020), (0.09, 0.028), (0.11, 0.036, 'k'), (0.125, 0.029), (0.15, 0.024),
                   (0.165, 0.016), (0.172, 0.004), (0.168, -0.008), (0.15, -0.020), (0.11, -0.028),
                   (0.06, -0.024), (0.02, -0.014), (0.0, -0.010)])
    eye = ellipse(0.148, 0.004, 0.0055, 0.0055, 12)
    gill = arc_slit(0.122, 0.0, 0.018, -1.1, 1.1, 0.0035)
    tail = smooth([(0.006, 0.008), (-0.012, 0.010), (-0.034, 0.026, 'k'), (-0.026, 0.004), (-0.016, 0.0),
                   (-0.026, -0.004), (-0.034, -0.026, 'k'), (-0.012, -0.010), (0.006, -0.008)])
    return {
        'fish': ([body], [eye, gill], 230, {'tail': (0.0, 0.0)}),
        'fish_tail': ([tail], [], 230, {}),
    }


def dolphin():
    # the body, hinge at the tail stock; a long-beaked common dolphin's beak, melon and falcate dorsal fin
    body = smooth([(0.0, 0.10), (0.25, 0.16), (0.55, 0.20), (0.68, 0.22), (0.76, 0.43, 'k'), (0.80, 0.40),
                   (0.86, 0.30), (0.95, 0.22), (1.15, 0.17), (1.32, 0.12), (1.42, 0.075), (1.50, 0.035),
                   (1.66, 0.012, 'k'), (1.66, 0.002, 'k'), (1.50, -0.010), (1.40, -0.035), (1.20, -0.13),
                   (0.95, -0.18), (0.60, -0.17), (0.30, -0.12), (0.0, -0.075)])
    eye = ellipse(1.38, 0.025, 0.022, 0.017, 14)
    mouth = slit((1.40, -0.006), (1.58, 0.003), 0.010)
    # the hourglass on the flank (the common dolphin's crossed pattern), cut as lace: two lobes meeting under the fin
    hour = [arc_slit(1.05, 0.30, 0.34, -2.25, -1.25, 0.022), arc_slit(0.45, -0.32, 0.36, 0.55, 1.75, 0.022),
            arc_slit(0.80, 0.24, 0.40, -2.35, -1.05, 0.020)]
    dots = [ellipse(0.40 + 0.11 * k, 0.04 + 0.025 * math.sin(k), 0.017, 0.017, 10) for k in range(4)]
    stock = smooth([(0.03, 0.10), (-0.10, 0.08), (-0.25, 0.055), (-0.38, 0.035), (-0.40, 0.0), (-0.38, -0.03),
                    (-0.25, -0.045), (-0.10, -0.06), (0.03, -0.075)])
    fluke = smooth([(0.03, 0.03), (-0.06, 0.07), (-0.16, 0.17, 'k'), (-0.13, 0.07), (-0.10, 0.0), (-0.13, -0.07),
                    (-0.16, -0.17, 'k'), (-0.06, -0.07), (0.03, -0.03)])
    flipper = smooth([(0.03, 0.03), (-0.08, 0.02), (-0.22, -0.06), (-0.30, -0.12, 'k'), (-0.16, -0.06),
                      (0.0, -0.03)])
    return {
        'dolphin': ([body], [eye, mouth] + hour + dots, 105, {'stock': (0.0, 0.0), 'flipper': (1.12, -0.10)}),
        'dolphin_stock': ([stock], [], 105, {'fluke': (-0.38, 0.0)}),
        'dolphin_fluke': ([fluke], [], 105, {}),
        'dolphin_flipper': ([flipper], [], 105, {}),
    }


def gannet():
    # hinge at the shoulder; a dagger bill, a pointed tail
    body = smooth([(0.50, 0.025, 'k'), (0.36, 0.04), (0.30, 0.065), (0.24, 0.06), (0.16, 0.04), (0.04, 0.05),
                   (-0.12, 0.045), (-0.30, 0.02), (-0.42, 0.006, 'k'), (-0.30, -0.015), (-0.12, -0.05),
                   (0.06, -0.065), (0.20, -0.04), (0.30, 0.012), (0.50, 0.018, 'k')])
    eye = ellipse(0.31, 0.045, 0.011, 0.011, 10)
    bill = slit((0.33, 0.028), (0.47, 0.022), 0.006)
    # the wing seen a little from above, broad, as a cut-out bird's is: the arm to the wrist, then the hand
    inner = smooth([(0.0, 0.04), (0.12, 0.06), (0.30, 0.06), (0.40, 0.05), (0.41, -0.06), (0.30, -0.12),
                    (0.12, -0.14), (-0.02, -0.08)])
    outer = smooth([(0.0, 0.05), (0.20, 0.05), (0.42, 0.025), (0.56, 0.0, 'k'), (0.42, -0.05), (0.22, -0.10),
                    (0.0, -0.11)])
    # the flight feathers: snips into the trailing edge
    snips = [slit((0.06 + 0.075 * k, -0.105 + 0.012 * k), (0.10 + 0.078 * k, -0.045), 0.010) for k in range(6)]
    isnips = [slit((0.05 + 0.075 * k, -0.13), (0.07 + 0.075 * k, -0.07), 0.010) for k in range(5)]
    return {
        'gannet': ([body], [eye, bill], 150, {'wing': (0.08, 0.02)}),
        'gannet_wing': ([inner], isnips, 150, {'hand': (0.38, 0.0)}),
        'gannet_hand': ([outer], snips, 150, {}),
    }


def shark():
    # a bronze whaler: hinge at the tail's root
    body = smooth([(0.0, 0.07), (0.30, 0.14), (0.55, 0.17), (0.64, 0.23), (0.86, 0.50, 'k'), (0.92, 0.46),
                   (1.02, 0.25), (1.30, 0.22), (1.65, 0.17), (1.90, 0.11), (2.05, 0.04), (2.10, -0.01),
                   (2.02, -0.07), (1.80, -0.12), (1.45, -0.16), (1.30, -0.18), (1.02, -0.48, 'k'),
                   (1.00, -0.38), (0.92, -0.20), (0.60, -0.18), (0.42, -0.16), (0.34, -0.26, 'k'),
                   (0.28, -0.14), (0.15, -0.10), (0.0, -0.06)])
    second = smooth([(0.20, 0.12), (0.25, 0.22, 'k'), (0.32, 0.14)])
    eye = ellipse(1.82, 0.05, 0.025, 0.02, 12)
    gills = [slit((1.40 + 0.055 * k, 0.07), (1.37 + 0.055 * k, -0.07), 0.018) for k in range(5)]
    tail = smooth([(0.04, 0.07), (-0.10, 0.10), (-0.28, 0.24), (-0.52, 0.50, 'k'), (-0.40, 0.25), (-0.30, 0.05),
                   (-0.34, -0.10), (-0.42, -0.26, 'k'), (-0.22, -0.12), (-0.06, -0.08), (0.04, -0.06)])
    return {
        'shark': ([body, second], [eye] + gills, 92, {'tail': (0.0, 0.0)}),
        'shark_tail': ([tail], [], 92, {}),
    }


def bits():
    ring = ellipse(0.0, 0.0, 0.05, 0.05, 32)
    hole = ellipse(0.0, 0.0, 0.034, 0.034, 32)
    drop = smooth([(0.0, 0.06, 'k'), (0.02, 0.0), (0.0, -0.025), (-0.02, 0.0)])
    disc = ellipse(0.0, 0.0, 0.042, 0.042, 32)
    # the crown of water round a gannet's hole: tongues standing up and leaning out, cut in one piece, its foot
    # on the surface (the hinge)
    tips = [(-0.50, 0.30), (-0.36, 0.46), (-0.20, 0.38), (-0.07, 0.56), (0.07, 0.50), (0.21, 0.40), (0.36, 0.48),
            (0.50, 0.28)]
    crown = [(0.50, -0.04, 'k'), (0.58, 0.10)]
    for k, (x, y) in enumerate(reversed(tips)):
        lean = 0.12 * x
        crown += [(x + lean + 0.03, y * 0.6), (x + lean, y, 'k'), (x + lean - 0.035, y * 0.55)]
        if k < len(tips) - 1:
            crown.append((x - 0.07, y * 0.28))
    crown += [(-0.60, 0.10), (-0.50, -0.04, 'k')]
    return {
        'bubble': ([ring], [hole], 640, {}),
        'drop': ([drop], [], 640, {}),
        'disc': ([disc], [], 640, {}),
        'crown': ([smooth(crown)], [], 150, {}),
    }


def pieces():
    out = {}
    for f in (sardine, dolphin, gannet, shark, bits):
        out.update(f())
    return out


def cut(card, holes, ppm, pad):
    """One piece cut at SS times its sheet size: (image, box in metres)."""
    xs = [p[0] for poly in card for p in poly]
    ys = [p[1] for poly in card for p in poly]
    x0, x1, y0, y1 = min(xs) - pad / ppm, max(xs) + pad / ppm, min(ys) - pad / ppm, max(ys) + pad / ppm
    w, h = math.ceil((x1 - x0) * ppm), math.ceil((y1 - y0) * ppm)
    x1, y1 = x0 + w / ppm, y0 + h / ppm
    img = Image.new('L', (w * SS, h * SS), 0)
    d = ImageDraw.Draw(img)

    def px(p):
        return ((p[0] - x0) * ppm * SS, (y1 - p[1]) * ppm * SS)

    for poly in card:
        d.polygon([px(p) for p in poly], fill=255)
    for poly in holes:
        d.polygon([px(p) for p in poly], fill=0)
    img = img.resize((w, h), Image.Resampling.BOX).filter(ImageFilter.GaussianBlur(0.8))
    return img, (x0, y0, x1, y1)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--preview', help='also write the sheet, magnified, here')
    args = ap.parse_args()
    sheet = Image.new('L', (SHEET, SHEET), 0)
    meta = {}
    x, y, row = 2, 2, 0
    for name, (card, holes, ppm, joints) in pieces().items():
        img, box = cut(card, holes, ppm, 3)
        if x + img.width + 2 > SHEET:
            x, y, row = 2, y + row + 3, 0
        if y + img.height > SHEET:
            raise SystemExit('the sheet is full')
        sheet.paste(img, (x, y))
        meta[name] = {'px': [x, y, img.width, img.height], 'box': [round(v, 5) for v in box],
                      'joints': {k: list(v) for k, v in joints.items()}}
        x += img.width + 3
        row = max(row, img.height)
    OUT.mkdir(parents=True, exist_ok=True)
    sheet.save(OUT / 'figures.png', optimize=True)
    (OUT / 'figures.json').write_text(json.dumps({'size': SHEET, 'pieces': meta}, indent=1) + '\n')
    if args.preview:
        sheet.point([0] * 128 + [255] * 128).save(args.preview)
    print(f'{len(meta)} pieces, the sheet filled to row {y + row} of {SHEET}')


if __name__ == '__main__':
    main()
