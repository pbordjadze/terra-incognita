#!/usr/bin/env python3
"""Lyrebirds' placeholder icon (toys/lyrebirds/icon.png, 1024 px), cut from the toy's own picture: the near
bird dancing on its mound, tail thrown over its head, from a full-size shot of plans/switches.json. The name
and the final icon are the owner's.

    cargo run -p lyrebirds --bin lyrebirds-check --release -- play toys/lyrebirds/plans/switches.json /tmp/lb
    python3 tools/toys/lyrebirds/icon.py /tmp/lb/dancing.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main(shot: str) -> None:
    im = Image.open(shot).convert('RGB')
    w, h = im.size
    # the near half's bird: a square from the floor's middle up past the fan
    side = int(w * 0.62)
    cx, cy = int(w * 0.56), int(h * 0.715)
    box = (cx - side // 2, cy - side // 2, cx + side // 2, cy + side // 2)
    im.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(ROOT / 'toys' / 'lyrebirds' / 'icon.png')


if __name__ == '__main__':
    main(sys.argv[1])
