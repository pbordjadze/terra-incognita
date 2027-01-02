#!/usr/bin/env python3
"""The Royal Game of Ur's placeholder icon (toys/ur/icon.png, 1024 px): the toy's own picture at the end of
a game, cropped square about the winner's end: the board's small block with its rosettes, the dice, and the
seal beside its strip of seven figures, fired red. The name and the final icon are the owner's.

    python3 tools/toys/ur/icon.py [path/to/ur-check]   # default: $CARGO_TARGET_DIR or toys/target, release
"""
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main():
    target = Path(os.environ.get('CARGO_TARGET_DIR', ROOT / 'toys' / 'target'))
    check = Path(sys.argv[1]) if len(sys.argv) > 1 else target / 'release' / 'ur-check'
    plan = json.loads((ROOT / 'toys' / 'ur' / 'plans' / 'end.json').read_text())
    plan.update({'seconds': 21, 'shots': [8 + 0.5 * k for k in range(25)], 'events': []})
    plan.pop('audio', None)
    with tempfile.TemporaryDirectory() as tmp:
        p = Path(tmp) / 'icon.json'
        p.write_text(json.dumps(plan))
        subprocess.run([str(check), 'play', str(p), str(Path(tmp) / 'out')], check=True,
                       stdout=subprocess.DEVNULL)
        def red(path):
            # how fired the near strip is: red over green along the bottom of the picture
            im = Image.open(path).convert('RGB')
            w, h = im.size
            px = im.crop((0, h - h // 12, w, h)).resize((1, 1)).getpixel((0, 0))
            return px[0] - px[1] if isinstance(px, tuple) else 0
        shot = max(sorted((Path(tmp) / 'out').glob('*.png')), key=red)
        im = Image.open(shot).convert('RGB')
        w, h = im.size
        # square, clear of the corner's mark
        side = int(w * 0.85)
        box = (int(w * 0.03), h - side - int(h * 0.012), int(w * 0.03) + side, h - int(h * 0.012))
        im.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys' / 'ur' / 'icon.png')
    print(ROOT / 'toys' / 'ur' / 'icon.png')


if __name__ == '__main__':
    main()
