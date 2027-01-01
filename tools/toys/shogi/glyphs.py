#!/usr/bin/env python3
"""The faces written on Shogi's pieces, cut as a sheet for the key block (toys/shogi/data/faces.png).

    python3 tools/toys/shogi/glyphs.py [--font <YujiSyuku-Regular.ttf>] [--preview <png>]

A piece carries its name in two characters stacked (王将, 飛車, 歩兵...), and its promoted side one or two in
red (龍王, 龍馬, 全, 圭, 杏, と), written by a calligrapher and cut or lacquered into the wood. Here they are
written in Yuji Syuku (the Yuji Project Authors, SIL Open Font License 1.1: toys/shogi/data/OFL.txt), a
brush face, fetched at build time from Google Fonts' repository and checked by its SHA-256.

The sheet is one channel, ink 255 on 0, FACES in order, COLS a row, each cell CELL_W x CELL_H with the
characters centred and the cell's middle the piece's face; two characters share the height, one is
written larger. The toy reads the same order (toys/shogi/src/scene.rs, `face`).
"""
import argparse
import hashlib
import shutil
import tempfile
import urllib.request
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

URL = "https://raw.githubusercontent.com/google/fonts/main/ofl/yujisyuku/YujiSyuku-Regular.ttf"
SHA256 = "82728ebafc8c97391e2dab633414a806f344b8e4e2227d307179f07b548fca61"
FACES = ["王将", "玉将", "飛車", "角行", "金将", "銀将", "桂馬", "香車", "歩兵",
         "龍王", "龍馬", "全", "圭", "杏", "と"]
COLS = 8
CELL_W, CELL_H = 112, 224
ROOT = Path(__file__).resolve().parents[3]


def font_file(given: str | None) -> Path:
    if given:
        path = Path(given)
    else:
        path = Path(tempfile.gettempdir()) / "shogi-YujiSyuku-Regular.ttf"
        if not path.exists():
            with urllib.request.urlopen(URL) as r, open(path, "wb") as f:
                shutil.copyfileobj(r, f)
    if hashlib.sha256(path.read_bytes()).hexdigest() != SHA256:
        raise SystemExit(f"{path} is not the Yuji Syuku this sheet was cut from")
    return path


def cell(font: Path, face: str) -> Image.Image:
    big = 4
    w, h = CELL_W * big, CELL_H * big
    img = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(img)
    n = len(face)
    # two characters each take half the height, a little condensed as on the wood; one is larger
    size = int(h * (0.46 if n == 2 else 0.62))
    f = ImageFont.truetype(str(font), size)
    for i, ch in enumerate(face):
        box = d.textbbox((0, 0), ch, font=f)
        gw, gh = int(box[2] - box[0]), int(box[3] - box[1])
        glyph = Image.new("L", (gw + 8, gh + 8), 0)
        ImageDraw.Draw(glyph).text((4 - box[0], 4 - box[1]), ch, fill=255, font=f)
        # condensed a little across, as a piece's characters are
        sx = 0.86 if n == 2 else 0.9
        glyph = glyph.resize((max(1, int(glyph.width * sx)), glyph.height), Image.Resampling.LANCZOS)
        cy = h * (0.27 + 0.47 * i) if n == 2 else h * 0.5
        img.paste(glyph, (int(w / 2 - glyph.width / 2), int(cy - glyph.height / 2)), glyph)
    return img.resize((CELL_W, CELL_H), Image.Resampling.BOX)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--font")
    ap.add_argument("--preview")
    a = ap.parse_args()
    font = font_file(a.font)
    rows = (len(FACES) + COLS - 1) // COLS
    sheet = Image.new("L", (COLS * CELL_W, rows * CELL_H), 0)
    for i, face in enumerate(FACES):
        sheet.paste(cell(font, face), ((i % COLS) * CELL_W, (i // COLS) * CELL_H))
    out = ROOT / "toys/shogi/data/faces.png"
    sheet.save(out, optimize=True)
    print(f"{out}: {sheet.width}x{sheet.height}, {out.stat().st_size // 1024} KB")
    if a.preview:
        Image.eval(sheet, lambda v: 255 - v).save(a.preview)


if __name__ == "__main__":
    main()
