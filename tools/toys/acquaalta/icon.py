#!/usr/bin/env python3
"""Acqua Alta's placeholder icon (1024 px, toys/acquaalta/icon.png), from its own lantern glass: the Basilica
and the Campanile from `data/slide.png`, mirrored below in the high water in wavering strokes, as the band
paints it. The name and the final icon are the owner's.

    python3 tools/toys/acquaalta/icon.py
"""

from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
TOY = ROOT / "toys" / "acquaalta"
N = 1024
FOOT = 1121  # the Basilica's foot on the slide (view.rs's foot())


def main() -> None:
    slide = (
        np.asarray(
            Image.open(TOY / "data" / "slide.png").convert("RGB"), dtype=np.float32
        )
        / 255.0
    )
    k = N / slide.shape[1]
    top_h = int(N * 0.66)
    rows = int(top_h / k)
    above = slide[FOOT - rows : FOOT]
    up = (
        np.asarray(
            Image.fromarray((above * 255).astype(np.uint8)).resize(
                (N, top_h), Image.Resampling.LANCZOS
            ),
            dtype=np.float32,
        )
        / 255.0
    )
    rng = np.random.default_rng(1892)
    below = N - top_h
    water = np.zeros((below, N, 3), dtype=np.float32)
    wash = np.array([0.07, 0.15, 0.19], dtype=np.float32)
    for y in range(below):
        shift = int((rng.random() - 0.5) * 14 * (1 + y / below))
        src = np.roll(up[top_h - 1 - min(y, top_h - 1)], shift, axis=0)
        fres = 1.0 - 0.6 * y / below
        water[y] = np.minimum(wash + src * 1.1 * fres, 0.95)
        if rng.random() < 0.12:
            water[y] *= 0.55  # a ruled ripple
    pic = np.concatenate([up, water], axis=0)
    light = np.array([1.0, 0.9, 0.74], dtype=np.float32)
    out = np.sqrt(np.clip(pic**2 * light * 1.25, 0, 1))
    Image.fromarray((out * 255 + 0.5).astype(np.uint8)).save(
        TOY / "icon.png", optimize=True
    )
    print(f"{(TOY / 'icon.png').relative_to(ROOT)}: {N}x{N}")


if __name__ == "__main__":
    main()
