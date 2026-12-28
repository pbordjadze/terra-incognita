#!/usr/bin/env python3
"""Foucault's Pendulum's placeholder icon (toys/pendulum/icon.png, 1024 px), cut from the toy's own render: the ring
of pegs and the swing's long exposure over it. The name and the final icon are the owner's.

    cd toys && cargo run --release -p pendulum --bin pendulum-check -- play pendulum/plans/turn.json build/pendulum/out
    python3 tools/toys/pendulum/icon.py toys/build/pendulum/out/turning.png
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    shot = Image.open(sys.argv[1]).convert('RGB')
    w, h = shot.size
    # the ring fills the width a little below the middle of a phone's frame (scene.rs: its middle at 55%)
    side = int(w * 0.98)
    left = (w - side) // 2
    top = int(h * 0.55 - side * 0.52)
    icon = shot.crop((left, top, left + side, top + side)).resize((1024, 1024), Image.Resampling.LANCZOS)
    icon.save(ROOT / 'toys' / 'pendulum' / 'icon.png')


if __name__ == '__main__':
    main()
