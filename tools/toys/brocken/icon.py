"""The Brocken Spectre's icon (toys/brocken/icon.png, 1024 px), drawn by the toy itself: its check plays a
short plan (a held finger lifting the walker's arms as a bank of cloud stands at the ridge), and the square
round the giant's head and glory is cut from the shot. The name and the final icon are the owner's.

    python3 tools/toys/brocken/icon.py      # from the repository's root; builds the check if needed
"""

import json
import subprocess
import tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
PLAN = {
    "_": "The icon's moment: the giant with its arms up in a glory.",
    "size": [1179, 2556],
    "ppp": 3,
    "seconds": 12,
    "fps": 30,
    "events": [{"t": 8.0, "hold": [196, 240], "for": 4.0}],
    "shots": [{"t": 11.5, "name": "icon"}],
}


def main():
    toys = ROOT / "toys"
    subprocess.run(["cargo", "build", "--release", "-q", "-p", "brocken", "--bin", "brocken-check"], cwd=toys, check=True)
    with tempfile.TemporaryDirectory() as tmp:
        plan = Path(tmp) / "icon.json"
        plan.write_text(json.dumps(PLAN))
        out = Path(tmp) / "out"
        subprocess.run([str(toys / "target/release/brocken-check"), "play", str(plan), str(out)], check=True, capture_output=True)
        shot = Image.open(out / "icon.png").convert("RGB")
    w, h = shot.size
    side = int(w * 0.92)
    top = int(h * 0.335)
    box = ((w - side) // 2, top, (w + side) // 2, top + side)
    shot.crop(box).resize((1024, 1024), Image.Resampling.LANCZOS).save(toys / "brocken/icon.png")
    print("wrote toys/brocken/icon.png")


if __name__ == "__main__":
    main()
