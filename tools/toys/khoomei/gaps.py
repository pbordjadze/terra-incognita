"""The quiet gaps in a played plan's sound, for khoomei: every quarter second whose level falls under a line,
so a breath or the wait after a finger never drops the steppe to the wind alone.

    khoomei-check play toys/khoomei/plans/start.json <out-dir> --size 590x1278 --ppp 1.5
    python3 tools/toys/khoomei/gaps.py <out-dir>/audio.wav [line-dBFS, default -28]

Prints the median level and each quarter second under the line (its start, s: its level, dBFS RMS).
"""

import sys
import wave

import numpy as np


def main() -> None:
    path = sys.argv[1]
    line = float(sys.argv[2]) if len(sys.argv) > 2 else -28.0
    with wave.open(path) as w:
        rate, chans, width = w.getframerate(), w.getnchannels(), w.getsampwidth()
        raw = w.readframes(w.getnframes())
    kind = {2: np.int16, 4: np.int32}[width]
    x = np.frombuffer(raw, dtype=kind).astype(float).reshape(-1, chans).mean(1)
    x /= float(2 ** (8 * width - 1))
    blk = rate // 4
    db = [20 * np.log10(np.sqrt(np.mean(x[i : i + blk] ** 2)) + 1e-9) for i in range(0, len(x) - blk, blk)]
    print(f"median {np.median(db):.1f} dBFS")
    print(" ".join(f"{i * 0.25:.2f}:{d:.0f}" for i, d in enumerate(db) if d < line) or "no gaps")


if __name__ == "__main__":
    main()
