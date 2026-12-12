#!/usr/bin/env python3
"""Gores' icon (toys/gores/icon.png, 1024 px), taken from the toy itself: its check plays the opening, and
the icon is the moment the skin opens off the ball like petals, cropped round the ball. Run from the
repository's root after building the check:

    cd toys && cargo build --release -p gores --bin gores-check && cd ..
    python3 tools/toys/assets.py gores && python3 tools/toys/gores/icon.py
"""
import json
import subprocess
import tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
N = 1024


def main():
    with tempfile.TemporaryDirectory() as tmp:
        plan = Path(tmp) / 'icon.json'
        plan.write_text(json.dumps({'size': [1600, 2600], 'ppp': 3, 'seconds': 3.9, 'fps': 24, 'events': [],
                                    'shots': [{'t': 3.9, 'name': 'icon'}]}))
        subprocess.run([str(ROOT / 'toys/target/release/gores-check'), 'play', str(plan), tmp, '--no-tap-check'],
                       check=True, stdout=subprocess.DEVNULL)
        im = Image.open(Path(tmp) / 'icon.png').convert('RGB')
        w, h = im.size
        side = int(w * 0.78)
        cx, cy = int(w * 0.5), int(h * 0.45)
        box = (cx - side // 2, cy - side // 2, cx + side // 2, cy + side // 2)
        im.crop(box).resize((N, N), Image.Resampling.LANCZOS).save(ROOT / 'toys/gores/icon.png')


if __name__ == '__main__':
    main()
