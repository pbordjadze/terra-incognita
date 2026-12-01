#!/usr/bin/env python3
"""The Lights' icon (toys/aurora/icon.png, 1024 px): a square from the toy's own render, the curtain
overhead rolled into a fold (plans/fold.json at 3 s), so the icon is drawn by the instrument itself.

    cd toys && cargo run --release -p aurora --bin aurora-check -- play aurora/plans/fold.json build/aurora/fold
    python3 tools/toys/aurora/icon.py [toys/build/aurora/fold/003.00.png]
"""

import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    src = (
        Path(sys.argv[1])
        if len(sys.argv) > 1
        else ROOT / "toys/build/aurora/fold/003.00.png"
    )
    im = Image.open(src).convert("RGB")
    w, h = im.size
    side = w
    top = int(h * 0.04)
    icon = im.crop((0, top, side, top + side)).resize(
        (1024, 1024), Image.Resampling.LANCZOS
    )
    out = ROOT / "toys/aurora/icon.png"
    icon.save(out)
    print(out)


if __name__ == "__main__":
    main()
