#!/usr/bin/env python3
"""Victoria's icon (toys/victoria/icon.png, 1024 px), taken from the toy itself: its check plays a square
plan a few seconds into the opening, when the near flower is open white and inked, and the icon is that
frame cropped round the flower. Run from the repository's root after building the check:

    cd toys && cargo build --release -p victoria --bin victoria-check && cd ..
    python3 tools/toys/victoria/icon.py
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
        plan.write_text(json.dumps({'size': [1600, 2600], 'ppp': 3, 'seconds': 9, 'fps': 24, 'events': [],
                                    'shots': [{'t': 9.0, 'name': 'icon'}]}))
        subprocess.run([str(ROOT / 'toys/target/release/victoria-check'), 'play', str(plan), tmp], check=True,
                       stdout=subprocess.DEVNULL)
        im = Image.open(Path(tmp) / 'icon.png').convert('RGB')
        w, h = im.size
        # the near flower sits a little below the middle; a square round it, with sky above
        side = int(w * 0.86)
        cx, cy = int(w * 0.5), int(h * 0.69)
        box = (cx - side // 2, cy - side // 2, cx + side // 2, cy + side // 2)
        im.crop(box).resize((N, N), Image.Resampling.LANCZOS).save(ROOT / 'toys/victoria/icon.png')


if __name__ == '__main__':
    main()
