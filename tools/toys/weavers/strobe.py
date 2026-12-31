#!/usr/bin/env python3
"""Whether a film's drawing blinks: the scene's ink going off and on from one frame to the next.

The flashes check measures light against WCAG's flash; a line drawing that vanishes for a frame and comes
back is dark-on-paper, far under its area of a quarter of 10 degrees at any one place, and slips past it.
This measures what the eye sees instead: each frame's ink (how much of it is darker than the paper) in
the upper part of the screen, where the tree and nest are, and counts the frames where it drops by more
than a fifth and comes back the next frame (a blink, the strobe's every other frame), and the frames
where over a third of it is gone at once (a wipe: the sheet cleared under a scene already drawn).

    python3 tools/toys/weavers/strobe.py <film>... [--half left|right]

A film is the check's film/ directory (NNNN.png) or an .mp4; `--half` measures one phone of an hstacked
pair. Frames are decoded by ffmpeg, small and grey.

Exit 1 if any film blinks.
"""

import subprocess
import sys
from pathlib import Path

import numpy as np

W = 120


def frames(film: str, half: str | None) -> list[np.ndarray]:
    src = str(Path(film) / "%04d.png") if Path(film).is_dir() else film
    crop = {"left": "crop=iw/2:ih:0:0,", "right": "crop=iw/2:ih:iw/2:0,"}.get(
        half or "", ""
    )
    probe = [
        "ffmpeg",
        "-v",
        "error",
        "-i",
        src,
        "-vf",
        f"{crop}scale={W}:-2",
        "-frames:v",
        "1",
    ]
    one = subprocess.run(
        [*probe, "-f", "rawvideo", "-pix_fmt", "gray", "-"],
        capture_output=True,
        check=True,
    )
    h = len(one.stdout) // W
    cmd = ["ffmpeg", "-v", "error", "-i", src, "-vf", f"{crop}scale={W}:{h}"]
    raw = subprocess.run(
        [*cmd, "-f", "rawvideo", "-pix_fmt", "gray", "-"],
        capture_output=True,
        check=True,
    )
    a = np.frombuffer(raw.stdout, dtype=np.uint8).astype(np.float32)
    return list(a.reshape(-1, h, W))


def ink(a: np.ndarray) -> float:
    top = a[: a.shape[0] * 3 // 5]
    paper = np.percentile(top, 90)
    return float((top < paper - 40).mean())


def blinks(series: list[float]) -> list[int]:
    out = []
    for i in range(1, len(series) - 1):
        a, b, c = series[i - 1], series[i], series[i + 1]
        if a <= 0 or c <= 0:
            continue
        if b < 0.8 * a and b < 0.8 * c:
            out.append(i)
    return out


def wipes(series: list[float]) -> list[int]:
    return [i for i in range(1, len(series)) if series[i] < 0.66 * series[i - 1]]


def main(args: list[str]) -> int:
    half = None
    if "--half" in args:
        i = args.index("--half")
        half = args[i + 1]
        args = args[:i] + args[i + 2 :]
    bad = False
    for d in args:
        series = [ink(f) for f in frames(d, half)]
        found = blinks(series) + wipes(series)
        lo = min(series) if series else 0.0
        hi = max(series) if series else 0.0
        state = "BLINKS" if found else "steady"
        print(
            f"{d}: {len(series)} frames, ink {lo:.3f}..{hi:.3f}, {len(found)} blinks or wipes: {state}"
        )
        if found:
            print("  at frames", found[:20])
            bad = True
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
