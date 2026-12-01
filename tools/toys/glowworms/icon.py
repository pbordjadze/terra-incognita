#!/usr/bin/env python3
"""Draws Waitomo's placeholder icon (toys/glowworms/icon.png, 1024 px) from code, its own tool so the shared
tools/toys/icon.py stays as it is: a ceiling of blue-green glowworm lights, the nearest with their beaded
snares hanging, over black water that mirrors them and carries one drip's rings.

    python3 tools/toys/glowworms/icon.py
"""
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[3]
N = 1024
GLOW = (40, 205, 235)
HORIZON = 690


def light(layer, x, y, r, a):
    d = ImageDraw.Draw(layer)
    d.ellipse([x - r, y - r, x + r, y + r], fill=GLOW + (a,))


def main():
    rnd = random.Random(7)
    img = Image.new('RGBA', (N, N), (3, 8, 10, 255))
    halo = Image.new('RGBA', (N, N), (0, 0, 0, 0))
    sharp = Image.new('RGBA', (N, N), (0, 0, 0, 0))
    lights = []
    for _ in range(420):
        # the vault: dense far off at the horizon, sparser and bigger overhead
        u = rnd.random() ** 1.6
        y = HORIZON - 30 - u * (HORIZON - 40)
        near = 1.0 - (y / HORIZON)
        x = N / 2 + (rnd.random() - 0.5) * N * (0.55 + 0.9 * near)
        lights.append((x, y, 2 + 9 * near ** 1.5, 0.4 + 0.6 * rnd.random(), near))
    d = ImageDraw.Draw(sharp)
    for x, y, r, b, near in lights:
        light(halo, x, y, r * 3.5, int(70 * b))
        light(sharp, x, y, r, int(255 * b))
        if near > 0.55:
            for _ in range(rnd.randint(4, 8)):
                ox = x + rnd.uniform(-r, r)
                ln = rnd.uniform(40, 150) * near
                d.line([(ox, y), (ox, y + ln)], fill=GLOW + (40,), width=1)
                for k in range(int(ln // 11)):
                    yy = y + 6 + k * 11 + rnd.uniform(-2, 2)
                    rr = 1.6 + 1.4 * rnd.random()
                    d.ellipse([ox - rr, yy - rr, ox + rr, yy + rr], fill=GLOW + (int(200 * b / (1 + k * 0.25)),))
    # the stream's mirror, dimmer, below the horizon, with one drip's rings
    for x, y, r, b, near in lights:
        my = 2 * HORIZON - y
        if my < N + 20:
            light(halo, x, my, r * 3.0, int(28 * b))
            light(sharp, x, my, r * 0.8, int(90 * b))
    d = ImageDraw.Draw(img)
    img.alpha_composite(halo.filter(ImageFilter.GaussianBlur(16)))
    img.alpha_composite(sharp.filter(ImageFilter.GaussianBlur(1.2)))
    for i in range(1, 7):
        rx, ry = 34 * i, 9 * i
        d.ellipse([560 - rx, 840 - ry, 560 + rx, 840 + ry], outline=GLOW + (90 - i * 12,), width=3)
    img.convert('RGB').save(ROOT / 'toys' / 'glowworms' / 'icon.png')


if __name__ == '__main__':
    main()
