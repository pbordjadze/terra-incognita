#!/usr/bin/env python3
"""Draws Flytraps' icon from the toy itself (toys/flytrap/icon.png, 1024 px): plays a short square plan
with the release check to the opening's fifth second, when the near trap has shut on the spider and
holds four touches as four gold dabs, and crops the near trap. The name and the final icon are the owner's.

    python3 tools/toys/flytrap/icon.py          # builds flytrap-check if needed
"""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
TOYS = ROOT / "toys"
N = 1024
# the moment (seconds into the opening) and the crop, as shares of the square frame: left, top, size
AT = 4.5
CROP = (0.24, 0.17, 0.42)


def main() -> None:
    subprocess.run(
        [
            "cargo",
            "build",
            "--release",
            "-q",
            "-p",
            "flytrap",
            "--bin",
            "flytrap-check",
        ],
        cwd=TOYS,
        check=True,
    )
    with tempfile.TemporaryDirectory() as tmp:
        plan = Path(tmp) / "icon.json"
        plan.write_text(
            json.dumps(
                {
                    "size": [2 * N, 2 * N],
                    "ppp": 4,
                    "seconds": AT + 0.2,
                    "fps": 16,
                    "shots": [{"t": AT, "name": "icon"}],
                }
            )
        )
        out = Path(tmp) / "out"
        subprocess.run(
            [str(TOYS / "target/release/flytrap-check"), "play", str(plan), str(out)],
            cwd=TOYS,
            check=True,
            stdout=subprocess.DEVNULL,
        )
        img = Image.open(out / "icon.png").convert("RGB")
    x, y, s = (round(v * 2 * N) for v in CROP)
    img = img.crop((x, y, x + s, y + s)).resize((N, N), Image.Resampling.LANCZOS)
    dest = TOYS / "flytrap/icon.png"
    img.save(dest)
    print(dest, file=sys.stderr)


if __name__ == "__main__":
    main()
