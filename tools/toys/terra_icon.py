#!/usr/bin/env python3
"""Terra's app icon as an Icon Composer icon (toys/terra/AppIcon.icon), so iOS 26 and later draw it in Liquid
Glass, with its own dark, clear and tinted looks: the same globe of starlings at dusk as toys/terra/icon.png
(the owner's pick, B5b), drawn again bird by bird the way it was first drawn, but into layers:

- the sky: the icon's background fill, the dusk's two colours as a gradient (a night one in the dark look);
- the flock: the ball of birds, the continents a hint in it (the back group, drawn flat: glass on two thousand
  small birds gave each its own rim, a crumpled-foil noise that lost the silhouettes, CI's ictool renders of
  Jan 1 2027);
- the gathering: the few late birds flying in from the top right (the front group, glass that stands off the
  flock and throws its shadow on it).

Each bird layer has a dark-look picture as well (the same birds, pale against the night, as the icon's night
variants were drawn), and the system makes the clear and tinted looks from them. It also checks itself: the
layers laid over the sky must give back icon.png, the picture the owner picked, to within a level or two.

    python3 tools/toys/terra_icon.py            # from the repository's root; writes toys/terra/AppIcon.icon

Its output is committed (build.sh compiles it with actool on the Mac; no Python there). Needs numpy and Pillow.
"""
import json
import math
import random
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / 'toys' / 'terra' / 'AppIcon.icon'
N, SS = 1024, 2
S = N * SS
SOMERSET = (-2.787, 51.153)
# a starling seen from below, wings out: unit size, nose up (negative y), x across the wings
STARLING = [(0.0, -0.42), (0.10, -0.22), (0.30, -0.12), (0.98, -0.30), (0.42, 0.06), (0.14, 0.12), (0.16, 0.40),
            (0.0, 0.30), (-0.16, 0.40), (-0.14, 0.12), (-0.42, 0.06), (-0.98, -0.30), (-0.30, -0.12), (-0.10, -0.22)]
# B5b, "fainter still": the dusk's sky, black starlings, the sea's birds a dim violet, the land barely thicker
SKY = ('#3c4a7a', '#e9a06a')
INK, SEA_INK = (18, 14, 22), (60, 50, 70)
CONTRAST, SEA_KEEP, BIRDS, SIZE, FLOW, SEED = 0.32, 0.12, 2600, 0.023, 0.5, 5
AT, VIEW = (0.5, 0.52, 0.40), (-35.0, 25.0)
# the dark look: the night sky and pale birds of the icon's night drafts (B2), the sea's birds a little dimmer,
# so the continents stay the hint they are at dusk
NIGHT_SKY = ('#16243c', '#070d18')
NIGHT_INK, NIGHT_SEA_INK = (236, 230, 214), (176, 182, 198)

_geo = None


def land(lon, lat):
    """Signed distance to the coast in fine pixels of Globe/geo.png (positive on land)."""
    global _geo
    if _geo is None:
        _geo = np.asarray(Image.open(ROOT / 'Globe' / 'geo.png').convert('RGBA')).astype(np.float32) / 255.0
    t = _geo
    h, w = t.shape[:2]
    u = ((lon + 180.0) / 360.0 % 1.0) * w
    v = (90.0 - lat) / 180.0 * h
    u0 = np.floor(u).astype(int) % w
    v0 = np.clip(np.floor(v).astype(int), 0, h - 1)
    u1, v1 = (u0 + 1) % w, np.clip(v0 + 1, 0, h - 1)
    fu, fv = (u - np.floor(u))[..., None], (v - np.floor(v))[..., None]
    a = t[v0, u0] * (1 - fu) + t[v0, u1] * fu
    b = t[v1, u0] * (1 - fu) + t[v1, u1] * fu
    return ((a * (1 - fv) + b * fv)[..., 1] * 255 - 128) * 2.0


def project(lon, lat, cx, cy, r, lon0, lat0):
    lo, p, p0 = math.radians(lon - lon0), math.radians(lat), math.radians(lat0)
    x = math.cos(p) * math.sin(lo)
    y = math.cos(p0) * math.sin(p) - math.sin(p0) * math.cos(p) * math.cos(lo)
    return cx + x * r, cy - y * r


def vgrad(top, bottom):
    c = [np.array([int(h.lstrip('#')[i:i + 2], 16) / 255 for i in (0, 2, 4)], np.float32) for h in (top, bottom)]
    t = np.linspace(0, 1, N, dtype=np.float32)[:, None, None]
    return np.broadcast_to(c[0] * (1 - t) + c[1] * t, (N, N, 3)).copy()


def bird(d, x, y, size, heading, beat, col):
    c, s = math.cos(heading), math.sin(heading)
    pts = []
    for px, py in STARLING:
        if abs(px) > 0.3:  # the wings, raised or lowered with the beat
            py = py + beat * (abs(px) - 0.3) * 0.6
        qx, qy = px * size, py * size
        pts.append((x + qx * c - qy * s, y + qx * s + qy * c))
    d.polygon(pts, fill=col)


def flock():
    """Every bird as the original drew it, in its order and with its own random draws: (flock, late), each bird
    (x, y, size, heading, beat, alpha, on land)."""
    rnd = random.Random(SEED)
    cx, cy, R = S * AT[0], S * AT[1], S * AT[2]
    lon0, lat0 = VIEW
    p0 = math.radians(lat0)
    pts = []
    n = BIRDS * 6
    while n:
        u, v = rnd.uniform(-1, 1), rnd.uniform(-1, 1)
        if u * u + v * v <= 1:
            n -= 1
            pts.append((u, v, math.sqrt(1 - u * u - v * v)))
    u = np.array([p[0] for p in pts])
    v = np.array([p[1] for p in pts])
    z = np.array([p[2] for p in pts])
    la = np.degrees(np.arcsin(z * math.sin(p0) + v * math.cos(p0)))
    lo = lon0 + np.degrees(np.arctan2(u, z * math.cos(p0) - v * math.sin(p0)))
    dl = land(lo[None], la[None])[0]
    kept = []
    for i in range(len(pts)):
        onland = dl[i] > 0.0
        keep = (SEA_KEEP + (0.36 - SEA_KEEP) * CONTRAST) if onland else SEA_KEEP
        if rnd.random() < keep:
            kept.append((cx + u[i] * R, cy - v[i] * R, z[i], bool(onland)))
    # a few late birds flying in to join, from the top right down to Somerset: the globe gathering, not shedding
    bx0, by0 = project(*SOMERSET, cx, cy, R, lon0, lat0)
    P = [(bx0, by0), (cx + R * 0.95, cy - R * 0.70), (cx + R * 1.05, cy - R * 1.02), (cx + R * 0.70, cy - R * 1.06)]

    def at_t(t):
        m = 1 - t
        return (m**3 * P[0][0] + 3 * m * m * t * P[1][0] + 3 * m * t * t * P[2][0] + t**3 * P[3][0],
                m**3 * P[0][1] + 3 * m * m * t * P[1][1] + 3 * m * t * t * P[2][1] + t**3 * P[3][1])

    late = []
    for _ in range(int(BIRDS * 0.022)):
        t = 0.08 + 0.92 * rnd.random() ** 0.8
        x, y = at_t(t)
        x2, y2 = at_t(t - 0.02)  # toward the Earth
        head = math.atan2(y2 - y, x2 - x) + math.pi / 2
        w = R * (0.03 + 0.09 * t)
        late.append((x + rnd.gauss(0, w), y + rnd.gauss(0, w), head))
    kept.sort(key=lambda b: b[2])  # far birds first
    birds = []
    for x, y, zz, onland in kept:
        near = 0.55 + 0.45 * min(1.0, zz)
        heading = rnd.gauss(FLOW, 0.35)
        a = int(110 + 145 * min(1.0, zz))
        birds.append((x, y, S * SIZE * near * rnd.uniform(0.85, 1.15), heading, rnd.uniform(-0.5, 0.5), a, onland))
    gathering = [(x, y, S * SIZE * 1.55 * rnd.uniform(0.9, 1.1), head, rnd.uniform(-0.6, 0.6), 250, True)
                 for x, y, head in late]
    return birds, gathering


def ink(onland, land_ink, sea_ink):
    return tuple(int(sea_ink[k] + (land_ink[k] - sea_ink[k]) * (0.35 + 0.65 * CONTRAST)) for k in range(3)) \
        if onland else sea_ink


def layer(birds, land_ink, sea_ink):
    """The birds on a clear layer (RGBA, N px): drawn over black and over white as the original drew them over
    its sky, and the colour and coverage solved from the two, so they lay over any sky as they lay over dusk."""
    out = []
    for ground in (0, 255):
        img = Image.new('RGB', (S, S), (ground,) * 3)
        d = ImageDraw.Draw(img, 'RGBA')
        for x, y, size, heading, beat, a, onland in birds:
            bird(d, x, y, size, heading, beat, ink(onland, land_ink, sea_ink) + (a,))
        out.append(np.asarray(img.resize((N, N), Image.Resampling.LANCZOS)).astype(np.float32) / 255)
    black, white = out
    alpha = np.clip(1 - (white - black).mean(2), 0, 1)
    col = np.where(alpha[..., None] > 1e-3, black / np.maximum(alpha[..., None], 1e-3), 0)
    rgba = np.dstack([np.clip(col, 0, 1), alpha])
    return rgba


def over(sky, *layers):
    out = sky.copy()
    for l in layers:
        a = l[..., 3:4]
        out = out * (1 - a) + l[..., :3] * a
    return out


def save(rgba, path):
    Image.fromarray((rgba * 255 + 0.5).astype(np.uint8), 'RGBA').save(path, optimize=True)


def colour(hexstr):
    h = hexstr.lstrip('#')
    return 'srgb:' + ','.join(f'{int(h[i:i + 2], 16) / 255:.5f}' for i in (0, 2, 4)) + ',1.00000'


def gradient(top, bottom):
    return {'linear-gradient': [colour(top), colour(bottom)],
            'orientation': {'start': {'x': 0.5, 'y': 0.0}, 'stop': {'x': 0.5, 'y': 1.0}}}


def manifest():
    def birds(name, image, dark, glass):
        # (the tinted looks are made from the picture's lightness: the pale night birds, or the dark look's tint
        # lost the flock, nearly black on black)
        return {'name': name, 'glass': glass, 'image-name-specializations': [
            {'value': image}, {'appearance': 'dark', 'value': dark}, {'appearance': 'tinted', 'value': dark}]}
    return {
        'fill-specializations': [{'value': gradient(*SKY)}, {'appearance': 'dark', 'value': gradient(*NIGHT_SKY)}],
        # front first: the late birds, standing off the flock and shadowing it; then the ball of birds
        'groups': [
            {'name': 'Gathering', 'layers': [birds('Late birds', 'gathering.png', 'gathering-dark.png', True)],
             'lighting': 'individual', 'specular': True, 'shadow': {'kind': 'neutral', 'opacity': 0.5},
             'translucency': {'enabled': False, 'value': 0.0}},
            {'name': 'Flock', 'layers': [birds('Ball of birds', 'flock.png', 'flock-dark.png', False)],
             'lighting': 'combined', 'specular': False, 'shadow': {'kind': 'none', 'opacity': 0.0},
             'translucency': {'enabled': False, 'value': 0.0}},
        ],
        'supported-platforms': {'squares': 'shared'},
    }


def main():
    birds, gathering = flock()
    assets = OUT / 'Assets'
    assets.mkdir(parents=True, exist_ok=True)
    day = {'flock': layer(birds, INK, SEA_INK), 'gathering': layer(gathering, INK, INK)}
    night = {'flock': layer(birds, NIGHT_INK, NIGHT_SEA_INK), 'gathering': layer(gathering, NIGHT_INK, NIGHT_INK)}
    for k, rgba in day.items():
        save(rgba, assets / f'{k}.png')
        save(night[k], assets / f'{k}-dark.png')
    (OUT / 'icon.json').write_text(json.dumps(manifest(), indent=2) + '\n')
    # the check: the layers over the dusk give back the picked icon
    picked = np.asarray(Image.open(ROOT / 'toys' / 'terra' / 'icon.png').convert('RGB')).astype(np.float32) / 255
    again = over(vgrad(*SKY), day['flock'], day['gathering'])
    err = np.abs(again - picked) * 255
    print(f'layers over the sky vs icon.png: mean {err.mean():.2f}, 99th percentile {np.percentile(err, 99):.1f} levels')
    if err.mean() > 1.5:
        sys.exit('the layers no longer give back icon.png')
    preview = ROOT / 'toys' / 'build' / 'terra-icon'
    preview.mkdir(parents=True, exist_ok=True)
    Image.fromarray((again * 255 + 0.5).astype(np.uint8)).save(preview / 'default.png')
    dark = over(vgrad(*NIGHT_SKY), night['flock'], night['gathering'])
    Image.fromarray((dark * 255 + 0.5).astype(np.uint8)).save(preview / 'dark.png')
    print(f'wrote {OUT.relative_to(ROOT)}; flat previews in {preview.relative_to(ROOT)}')


if __name__ == '__main__':
    main()
