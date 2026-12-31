#!/usr/bin/env python3
"""Cairn's icon (toys/cairn/icon.png, 1024 px): the toy's own print of its cairn, taken by its headless
check on a square sheet, so the icon is the toy as it opens.

    CARGO_TARGET_DIR=... cargo build --release -p cairn    # in toys/
    python3 tools/toys/cairn/icon.py [<path to cairn-check>]

The check is run on a one-shot plan in a temporary directory; its picture is cropped round the cairn and
written as an opaque RGB PNG.
"""
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
N = 1024


def main():
    target = os.environ.get('CARGO_TARGET_DIR', str(ROOT / 'toys' / 'target'))
    check = sys.argv[1] if len(sys.argv) > 1 else str(Path(target) / 'release' / 'cairn-check')
    with tempfile.TemporaryDirectory() as tmp:
        plan = Path(tmp) / 'icon.json'
        plan.write_text(json.dumps({
            '_': 'The icon: the print come up on a square sheet.',
            'size': [N * 2, N * 2], 'ppp': 2, 'seconds': 4, 'fps': 20, 'events': [],
            'shots': [{'t': 3.8, 'name': 'icon'}],
        }))
        subprocess.run([check, 'play', str(plan), tmp], check=True, cwd=ROOT / 'toys' / 'cairn')
        img = Image.open(Path(tmp) / 'icon.png').convert('RGB')
    w, h = img.size
    # the cairn sits low in the sheet: a square round it, a little sky over its top
    side = int(min(w, h) * 0.62)
    left = (w - side) // 2
    top = int(h * 0.33)
    img = img.crop((left, top, left + side, top + side)).resize((N, N), Image.Resampling.LANCZOS)
    img.save(ROOT / 'toys' / 'cairn' / 'icon.png')


if __name__ == '__main__':
    main()
