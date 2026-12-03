#!/usr/bin/env python3
"""Cuts the stag beetle puppet out of a photograph, as Starewicz made his from real beetles: one male
Lucanus cervus, photographed from the side on a branch, cut into the pieces the toy poses on wires (the
body, the body without its wing cases for flight, a wing case, the antlers, an antenna, five legs).

The photograph: "European male stag beetle" by Omerv85, Wikimedia Commons, CC0 1.0 (public domain
dedication), https://commons.wikimedia.org/wiki/File:European_male_stag_beetle.jpg, used at the
Commons 1280 px thumbnail:
https://upload.wikimedia.org/wikipedia/commons/thumb/d/da/European_male_stag_beetle.jpg/1280px-European_male_stag_beetle.jpg

    pip install rembg onnxruntime pillow numpy      # the beetle is lifted off its background by rembg
    python3 tools/toys/stagbeetles/cut.py <photo.jpg>

Writes toys/stagbeetles/data/specimen.png (the pieces packed in one sheet, alpha the cut) and
toys/stagbeetles/src/pieces.rs (where each piece is in the sheet and in the photograph, and its anchors).
The photographed beetle is alive and wet with rain: the drops' small hard glints are taken down (`dull`), so
the shell's own broad sheen is what catches the light.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[3]
# the pieces' outlines and anchors are in the photograph's pixels less this (the crop they were traced on)
OFF = (150, 350)
# name: (outline, anchor a, anchor b)
PIECES = {
    'body': ([(330, 120), (370, 112), (430, 138), (447, 175), (442, 205), (462, 210), (520, 228), (545, 248),
              (600, 252), (642, 260), (702, 298), (762, 343), (790, 398), (790, 432), (762, 448), (700, 443),
              (640, 428), (600, 413), (560, 398), (520, 388), (490, 368), (460, 352), (430, 333), (405, 303),
              (380, 272), (350, 252), (328, 236), (338, 200), (322, 160)], (525, 390), (525, 390)),
    'forebody': ([(330, 120), (370, 112), (430, 138), (447, 175), (442, 205), (462, 210), (520, 228), (540, 248),
                  (528, 300), (518, 388), (490, 368), (460, 352), (430, 333), (405, 303), (380, 272), (350, 252),
                  (328, 236), (338, 200), (322, 160)], (525, 390), (525, 390)),
    'elytron': ([(528, 248), (600, 252), (642, 260), (702, 298), (762, 343), (790, 398), (790, 432), (762, 448),
                 (700, 443), (640, 428), (600, 413), (560, 398), (520, 388), (512, 330)], (532, 268), (785, 420)),
    'jaws': ([(72, 172), (116, 96), (200, 70), (300, 86), (352, 116), (364, 160), (350, 200), (334, 240),
              (250, 240), (150, 220), (76, 198)], (346, 190), (88, 182)),
    'antenna': ([(302, 4), (332, 0), (354, 60), (354, 124), (334, 128), (316, 62)], (338, 122), (318, 10)),
    'leg_fore': ([(445, 352), (458, 370), (398, 442), (342, 512), (292, 572), (244, 612), (208, 664), (176, 656),
                  (198, 622), (248, 578), (288, 538), (328, 478), (373, 418), (420, 362)], (440, 358), (190, 652)),
    'leg_mid': ([(503, 388), (532, 392), (530, 450), (532, 520), (528, 600), (530, 672), (496, 672), (503, 600),
                 (506, 520), (508, 450)], (515, 393), (512, 668)),
    'leg_hind': ([(613, 412), (647, 416), (692, 468), (742, 518), (802, 552), (868, 565), (866, 604), (828, 600),
                  (788, 577), (728, 537), (678, 492), (623, 442)], (628, 422), (862, 585)),
    'leg_far_fore': ([(394, 303), (408, 326), (342, 352), (302, 382), (250, 395), (246, 373), (293, 360),
                      (333, 333)], (398, 316), (252, 386)),
    'leg_far_hind': ([(778, 393), (840, 396), (898, 398), (901, 422), (840, 417), (778, 420)], (784, 407),
                     (896, 411)),
}
PAD = 6
# the neighbourhood a glint is judged against (px)
R_DROP = 12
SHEET_W = 1024


def cutout(photo):
    from rembg import new_session, remove
    mask = remove(photo, session=new_session('isnet-general-use'), only_mask=True)
    rgb = np.asarray(photo.convert('RGB')).astype(np.float32) / 255
    a = np.asarray(mask).astype(np.float32) / 255
    # the fallen oak flower by its feet is orange and bright; the beetle never is
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    a[(r > 0.5) & (g > 0.3) & (b < 0.35) & (r > b * 1.8)] = 0
    return rgb, a


def blur(x, r):
    """A box blur of radius `r` along both axes of a 2D or 3D array."""
    for axis in (0, 1):
        c = np.cumsum(np.pad(x, [(r + 1, r) if k == axis else (0, 0) for k in range(x.ndim)], mode='edge'), axis=axis)
        x = (np.take(c, range(2 * r + 1, c.shape[axis]), axis=axis) - np.take(c, range(c.shape[axis] - 2 * r - 1), axis=axis)) / (2 * r + 1)
    return x


def bleed(rgb, a):
    """Colour carried out past the cut, so a filtered edge doesn't darken toward black."""
    w = (a > 0.5).astype(np.float32)
    acc, wt = rgb * w[..., None], w.copy()
    for _ in range(4):
        acc, wt = blur(acc, 3), blur(wt, 3)
    # (beyond the reach of the spreading, the photograph's own colour)
    fill = np.where((wt > 1e-3)[..., None], acc / np.maximum(wt, 1e-4)[..., None], rgb)
    return np.where((a > 0.5)[..., None], rgb, fill)


def dull(rgb, a):
    """The rain drops' glints taken down: a pixel much brighter than the shell round it (a small, hard
    highlight) is darkened to the shell's level, keeping its hue; the broad sheen of the chitin, wider than
    the neighbourhood, stays."""
    lum = rgb @ np.array([0.3, 0.59, 0.11], np.float32)
    w = (a > 0.5).astype(np.float32)
    near = blur(lum * w, R_DROP) / np.maximum(blur(w, R_DROP), 1e-3)
    level = near + 0.04
    k = np.where(lum > level, level / np.maximum(lum, 1e-4), 1.0)
    # soften the cut between darkened and kept, so a drop leaves no hard ring
    k = np.clip(blur(k, 1), 0.0, 1.0)
    return rgb * k[..., None]


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    photo = Image.open(sys.argv[1]).convert('RGB')
    rgb, a = cutout(photo)
    rgb = dull(rgb, a)
    pieces, x, y, row = [], PAD, PAD, 0
    for name, (outline, pa, pb) in PIECES.items():
        pts = [(u + OFF[0], v + OFF[1]) for u, v in outline]
        x0, y0 = min(p[0] for p in pts) - PAD, min(p[1] for p in pts) - PAD
        x1, y1 = max(p[0] for p in pts) + PAD, max(p[1] for p in pts) + PAD
        poly = Image.new('L', photo.size)
        ImageDraw.Draw(poly).polygon(pts, fill=255)
        poly = np.asarray(poly.filter(ImageFilter.GaussianBlur(1.0))).astype(np.float32) / 255
        alpha = a * poly
        col = bleed(rgb, alpha)
        w, h = x1 - x0, y1 - y0
        if x + w > SHEET_W:
            x, y, row = PAD, y + row + PAD, 0
        pieces.append((name, (x, y, w, h), (x0 - OFF[0], y0 - OFF[1]), pa, pb,
                       np.dstack([col[y0:y1, x0:x1], alpha[y0:y1, x0:x1]])))
        x, row = x + w + PAD, max(row, h)
    height = y + row + PAD
    sheet = np.zeros((height, SHEET_W, 4), np.float32)
    for _, (x, y, w, h), _, _, _, px in pieces:
        sheet[y:y + h, x:x + w] = px
    out = ROOT / 'toys/stagbeetles/data/specimen.png'
    Image.fromarray((np.clip(sheet, 0, 1) * 255 + 0.5).astype(np.uint8), 'RGBA').save(out, optimize=True)
    rs = ['//! Where each piece of the puppet is: generated by tools/toys/stagbeetles/cut.py from the photograph; do',
          '//! not edit. Sheet rectangles are in the sheet\'s pixels, `photo` and the anchors in the photograph\'s',
          '//! (as traced, less the crop).', '',
          'use crate::specimen::Piece;', '',
          f'pub const SHEET: [f32; 2] = [{SHEET_W}.0, {height}.0];', '']
    for name, (x, y, w, h), (pu, pv), pa, pb, _ in pieces:
        rs.append(f'pub const {name.upper()}: Piece = Piece {{')
        rs.append(f'    at: [{x}.0, {y}.0, {w}.0, {h}.0],')
        rs.append(f'    photo: [{pu}.0, {pv}.0],')
        rs.append(f'    a: [{pa[0]}.0, {pa[1]}.0],')
        rs.append(f'    b: [{pb[0]}.0, {pb[1]}.0],')
        rs.append('};')
    (ROOT / 'toys/stagbeetles/src/pieces.rs').write_text('\n'.join(rs) + '\n')
    print(f'{out}: {SHEET_W} x {height}, {len(pieces)} pieces')


if __name__ == '__main__':
    main()
