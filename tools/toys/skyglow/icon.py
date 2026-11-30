#!/usr/bin/env python3
"""Draws Skyglow's icon (1024 px, toys/skyglow/icon.png), as the toy draws its beams: on black, one amber
lamp low on the town's line throws a hollow cone of light up into haze, brightest along its grazing edges,
the stars faint behind it. The name and the final icon are the owner's.

    python3 tools/toys/skyglow/icon.py
"""
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
N = 1024


def cone(x: np.ndarray, y: np.ndarray) -> np.ndarray:
    """The light of a hollow cone seen from the side: apex low left, opening up and right, its edges bright."""
    ax, ay = 300.0, 820.0
    ux, uy = np.array([0.45, -0.89]) / np.hypot(0.45, -0.89)
    along = (x - ax) * ux + (y - ay) * uy
    across = (x - ax) * -uy + (y - ay) * ux
    half = np.maximum(along, 1.0) * 0.36
    r = np.abs(across) / half
    inside = (r < 1.0) & (along > 0)
    # the path through a hollow shell is longest where the ray grazes it: 1 / sqrt(1 - r^2), softened
    shell = np.where(inside, 1.0 / np.sqrt(np.maximum(1.0 - r * r, 0.02)), 0.0)
    edge = np.exp(-((1.0 - r) / 0.012) ** 2) * (along > 0)
    fade = np.exp(-np.maximum(along, 0) / 900.0)
    haze = 0.75 + 0.25 * np.sin(x / 37.0 + y / 53.0) * np.sin(y / 29.0 - x / 71.0)
    return (0.05 * shell + 0.9 * edge) * fade * haze


def main() -> None:
    y, x = np.mgrid[0:N, 0:N].astype(np.float64)
    light = cone(x, y)
    img = np.zeros((N, N, 3))
    amber = np.array([1.0, 0.62, 0.28])
    img += light[..., None] * amber
    # the glow over the town's line, and its lamps
    town = np.exp(-((y - 840) / 60.0) ** 2) * 0.18
    img += town[..., None] * amber
    rng = np.random.default_rng(7)
    for _ in range(260):
        ly = 830 + 190 * rng.uniform(0, 1) ** 1.6
        lx = rng.uniform(-200, 1224) * (0.35 + (ly - 830) / 190) + 512 * (0.65 - (ly - 830) / 190)
        img += (np.exp(-((x - lx) ** 2 + (y - ly) ** 2) / 18.0) * 0.9)[..., None] * amber
    for _ in range(70):
        sx, sy = rng.uniform(0, N), rng.uniform(0, 760)
        img += (np.exp(-((x - sx) ** 2 + (y - sy) ** 2) / rng.uniform(3, 9)) * rng.uniform(0.3, 0.8))[..., None]
    # the ground under the town, dark, lit only by its lamps
    img[y > 845] *= 0.35
    # the lamp itself
    img += (np.exp(-((x - 300) ** 2 + (y - 820) ** 2) / 60.0) * 2.0)[..., None] * np.array([1.0, 0.85, 0.6])
    out = ROOT / 'toys' / 'skyglow' / 'icon.png'
    Image.fromarray((np.clip(img, 0, 1) ** (1 / 1.3) * 255).astype(np.uint8)).save(out)
    print(out)


if __name__ == '__main__':
    main()
