#!/usr/bin/env python3
"""Keeps a check's film small on disk while it is played: each frame PNG the check has finished writing
(`<dir>/NNNN.png`, a few seconds old) becomes a half-size JPEG beside it (`NNNN.jpg`) and the PNG goes, so a
long film at the phone's size (some 4 MB a frame) takes a tenth of the room. Stops when the check's process has
gone and every frame is done. Then `pair.sh` (or ffmpeg with `%04d.jpg`) makes the film.

    python3 tools/toys/tides/shrink_film.py <pid of the check> <out>/film [<out>/friend/film ...]

Needs Pillow (`pip install pillow`).
"""

import os
import sys
import time
from pathlib import Path

from PIL import Image


def shrink(png: Path) -> None:
    with Image.open(png) as im:
        rgb = im.convert("RGB")
        rgb = rgb.resize((max(rgb.width // 2, 1), max(rgb.height // 2, 1)), Image.Resampling.LANCZOS)
        rgb.save(png.with_suffix(".jpg"), quality=90)
    png.unlink()


def alive(pid: int) -> bool:
    try:
        os.kill(pid, 0)
    except OSError:
        return False
    return True


def main() -> None:
    pid = int(sys.argv[1])
    dirs = [Path(d) for d in sys.argv[2:]]
    while True:
        running = alive(pid)
        now = time.time()
        for d in dirs:
            if not d.is_dir():
                continue
            for png in sorted(d.glob("*.png")):
                if not running or now - png.stat().st_mtime > 3.0:
                    shrink(png)
        if not running:
            return
        time.sleep(2.0)


if __name__ == "__main__":
    main()
