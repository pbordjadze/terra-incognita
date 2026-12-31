"""Kecak's placeholder icon (toys/kecak/icon.png, 1024 px), drawn by the toy itself: the disc at the moment the
whole circle's arms go up, rendered square by the check (the name and the final icon are the owner's).

    python3 tools/toys/kecak/icon.py [--check <kecak-check binary>]

The check binary defaults to $CARGO_TARGET_DIR/release/kecak-check (build it first:
`cd toys && cargo build --release -p kecak --bin kecak-check`).
"""

import argparse
import json
import os
import subprocess
import tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def main() -> None:
    ap = argparse.ArgumentParser()
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "toys" / "target"))
    ap.add_argument("--check", default=str(target / "release" / "kecak-check"))
    a = ap.parse_args()
    three = json.loads((ROOT / "toys" / "kecak" / "plans" / "three.json").read_text())
    top = next(s["t"] for s in three["shots"] if isinstance(s, dict) and s.get("name") == "top")
    plan = {"size": [1100, 1100], "ppp": 1, "seconds": top + 0.1, "fps": 24, "events": three["events"],
            "shots": [{"t": top, "name": "icon"}]}
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / "icon.json"
        p.write_text(json.dumps(plan))
        subprocess.run([a.check, "play", str(p), str(Path(d) / "out"), "--no-tap-check"], check=True,
                       cwd=ROOT / "toys", stdout=subprocess.DEVNULL)
        im = Image.open(Path(d) / "out" / "icon.png").convert("RGB")
    im = im.crop((38, 38, 1062, 1062))
    im.save(ROOT / "toys" / "kecak" / "icon.png")


if __name__ == "__main__":
    main()
