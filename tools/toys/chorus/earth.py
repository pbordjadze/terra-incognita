#!/usr/bin/env python3
"""The Chorus's Earth (toys/chorus/data/): the globe's own pictures turned into what a camera of 1908 had in
front of it, and the places where its wild birds sing.

    python3 tools/toys/chorus/earth.py

Kinemacolor photographed the real world in two exposures, so the toy needs the world's real colours to put
behind its two filters, not Terra's light map key: the land from the globe's month pictures
(Globe/ground/MM.jpg), the sea not the key's flat blue but dark by its depth (Globe/terrain.png's G), the
night's lights (Globe/ground/night.jpg). Four months (January, April, July, October); the toy takes the one
nearest the date.

Files, all equirectangular 1536 x 768 (longitude across from -180, latitude down from 90) unless said:
  earth-MM.jpg  RGB: the Earth by day in its own colours (quality 90)
  lights.png    grey: the cities' lights by night
  sites.bin     where the wild birds sing, little-endian: u32 n, then n x (i16 lon * 100, i16 lat * 100):
                points of a Fibonacci lattice on the sphere that fall on land (Globe/geo.png's R > 128) and not
                on the ice sheets (the July picture's near-white, low-saturation ground, or south of 60 S)
"""

import struct
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
GLOBE = ROOT / "Globe"
OUT = ROOT / "toys" / "chorus" / "data"
W, H = 1536, 768
MONTHS = (1, 4, 7, 10)
LATTICE = 24000  # points on the whole sphere; about 29% fall on land, fewer once the ice is left out


def load(path: Path, mode: str) -> np.ndarray:
    im = Image.open(path).convert(mode).resize((W, H), Image.Resampling.LANCZOS)
    return np.asarray(im).astype(np.float32) / 255.0


def sea_colour(depth: np.ndarray) -> np.ndarray:
    """The open sea dark navy, shelf seas a deeper teal (depth 0 shallow .. 1 deep)."""
    shallow = np.array([0.10, 0.22, 0.27], np.float32)
    deep = np.array([0.02, 0.05, 0.11], np.float32)
    k = np.clip(depth, 0.0, 1.0)[..., None] ** 0.5
    return shallow * (1.0 - k) + deep * k


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    geo = load(GLOBE / "geo.png", "RGBA")
    terrain = load(GLOBE / "terrain.png", "RGBA")
    # land 1 inside the coast, 0 at sea, eased across a pixel or two at the coast (fine distance, 128 + 8 d)
    d = (geo[..., 0] * 255.0 - 128.0) / 8.0
    land = np.clip(0.5 + d * 0.7, 0.0, 1.0)[..., None]
    # sea depth from terrain G (127 - depth / 87 m), 0 at the coast, 1 by about 4,000 m
    depth = np.clip((127.0 - terrain[..., 1] * 255.0) * 87.0 / 4000.0, 0.0, 1.0)
    sea = sea_colour(depth)
    # hillshade (terrain R, 128 flat, lit from the north-west), softened
    shade = np.clip(1.0 + (terrain[..., 0] * 255.0 - 128.0) / 128.0 * 0.7, 0.4, 1.6)[
        ..., None
    ]
    for m in MONTHS:
        ground = load(GLOBE / "ground" / f"{m:02d}.jpg", "RGB")
        # the key's pastel land given back its depth (the forests dark, the deserts tan) and its relief
        ground = np.clip((ground - 0.3) / 0.7, 0.0, 1.0) ** 1.3
        grey = ground.mean(axis=2, keepdims=True)
        ground = np.clip(grey + (ground - grey) * 1.5, 0.0, 1.0)
        ground = np.clip(ground * shade, 0.0, 1.0)
        rgb = ground * land + sea * (1.0 - land)
        Image.fromarray((rgb * 255.0 + 0.5).astype(np.uint8)).save(
            OUT / f"earth-{m:02d}.jpg", quality=90
        )
    lights = load(GLOBE / "ground" / "night.jpg", "L")
    Image.fromarray((lights * 255.0 + 0.5).astype(np.uint8)).save(
        OUT / "lights.png", optimize=True
    )

    july = load(GLOBE / "ground" / "07.jpg", "RGB")
    sites = []
    golden = np.pi * (3.0 - np.sqrt(5.0))
    for i in range(LATTICE):
        y = 1.0 - 2.0 * (i + 0.5) / LATTICE
        lat = float(np.degrees(np.arcsin(y)))
        lon = float((np.degrees(golden * i) + 180.0) % 360.0 - 180.0)
        px = min(int((lon + 180.0) / 360.0 * W), W - 1)
        py = min(int((90.0 - lat) / 180.0 * H), H - 1)
        if geo[py, px, 0] * 255.0 <= 132.0 or lat < -60.0:
            continue
        c = july[py, px]
        if c.min() > 0.8 and c.max() - c.min() < 0.08:
            continue  # the ice sheets: no songbird sings on Greenland's or Antarctica's ice
        sites.append((round(lon * 100.0), round(lat * 100.0)))
    with open(OUT / "sites.bin", "wb") as f:
        f.write(struct.pack("<I", len(sites)))
        for lon, lat in sites:
            f.write(struct.pack("<hh", lon, lat))
    print(f"{len(sites)} sites; files in {OUT}")


if __name__ == "__main__":
    main()
