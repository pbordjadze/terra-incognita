#!/usr/bin/env python3
"""Terra's Android launcher icon as an adaptive icon (with Android 13's themed one), from toys/terra/icon.png:
the dusk sky as the background layer, the globe of starlings as the foreground, scaled into the adaptive icon's
safe zone so every launcher's mask (Pixel's circle, Samsung's squircle) keeps the whole globe, and the
starlings alone as the monochrome layer the launcher tints. Its output is committed (the APK build needs no
Python packages): run it again when the icon changes, from the repository's root.

    python3 tools/toys/android_icon.py toys/terra/icon.png toys/android/app/src/main/res
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

# the adaptive icon's layers are 108 dp; the mask keeps at least the middle 72, the safe zone 66
SIZE = 432          # 108 dp at xxxhdpi
GLOBE = 56 / 108    # the flock's box: its corner birds stay inside a round mask


def layers(src: Path):
    a = np.asarray(Image.open(src).convert('RGB')).astype(np.float32)
    w = a.shape[1]
    # the sky: each row's colour at the picture's edges, where no bird is
    sky = np.median(np.concatenate([a[:, :40], a[:, -40:]], 1), axis=1)
    bg = np.repeat(sky[:, None, :], w, 1)
    # a bird is darker than its sky: its alpha by how much
    dark = np.clip((bg.mean(2) - a.mean(2)) / np.maximum(bg.mean(2) * 0.85, 1), 0, 1)
    alpha = np.clip(dark * 1.6, 0, 1)
    fg = np.dstack([a, alpha * 255]).astype(np.uint8)
    return Image.fromarray(bg.astype(np.uint8)), Image.fromarray(fg, 'RGBA')


def main():
    src, res = Path(sys.argv[1]), Path(sys.argv[2])
    bg, fg = layers(src)
    out = res / 'drawable-nodpi'
    out.mkdir(parents=True, exist_ok=True)
    bg.resize((SIZE, SIZE), Image.Resampling.LANCZOS).save(out / 'ic_launcher_background.png')
    # the globe of birds into the safe zone, on a clear layer
    box = fg.getbbox() or (0, 0, fg.width, fg.height)
    globe = fg.crop(box)
    s = SIZE * GLOBE / max(globe.size)
    globe = globe.resize((round(globe.width * s), round(globe.height * s)), Image.Resampling.LANCZOS)
    layer = Image.new('RGBA', (SIZE, SIZE), (0, 0, 0, 0))
    at = ((SIZE - globe.width) // 2, (SIZE - globe.height) // 2)
    layer.alpha_composite(globe, at)
    layer.save(out / 'ic_launcher_foreground.png')
    # the themed icon: the same birds, white where they are, for the launcher to tint
    mono = Image.new('RGBA', (SIZE, SIZE), (0, 0, 0, 0))
    white = Image.new('RGBA', globe.size, (255, 255, 255, 255))
    white.putalpha(globe.getchannel('A'))
    mono.alpha_composite(white, at)
    mono.save(out / 'ic_launcher_monochrome.png')
    anydpi = res / 'mipmap-anydpi-v26'
    anydpi.mkdir(parents=True, exist_ok=True)
    (anydpi / 'ic_launcher.xml').write_text(
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<!-- written by tools/toys/android_icon.py -->\n'
        '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
        '    <background android:drawable="@drawable/ic_launcher_background" />\n'
        '    <foreground android:drawable="@drawable/ic_launcher_foreground" />\n'
        '    <monochrome android:drawable="@drawable/ic_launcher_monochrome" />\n'
        '</adaptive-icon>\n')


if __name__ == '__main__':
    main()
