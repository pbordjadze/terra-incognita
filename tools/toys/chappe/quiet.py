"""The Line's sound, read for stretches of near-silence: a WAV's level in half-second windows, and every run
of windows quieter than a threshold for longer than a limit (the critics' "no stretch of near-silence").

Run: python3 tools/toys/chappe/quiet.py <audio.wav> [--below -40] [--longer 1.5]
"""

import argparse
import math
import struct
import wave


def windows(path: str, size: float = 0.5) -> list[float]:
    with wave.open(path) as w:
        rate, ch, width = w.getframerate(), w.getnchannels(), w.getsampwidth()
        raw = w.readframes(w.getnframes())
    if width == 2:
        xs = [v / 32768.0 for v in struct.unpack(f"<{len(raw) // 2}h", raw)]
    else:
        xs = list(struct.unpack(f"<{len(raw) // 4}f", raw))
    n = int(rate * size) * ch
    out = []
    for i in range(0, len(xs) - n + 1, n):
        part = xs[i : i + n]
        rms = math.sqrt(sum(x * x for x in part) / len(part))
        out.append(20 * math.log10(max(rms, 1e-9)))
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("wav")
    ap.add_argument("--below", type=float, default=-40.0)
    ap.add_argument("--longer", type=float, default=1.5)
    a = ap.parse_args()
    levels = windows(a.wav)
    print(f"windows {len(levels)}, quietest {min(levels):.1f} dB, loudest {max(levels):.1f} dB")
    run = 0
    bad = 0
    for i, db in enumerate(levels + [0.0]):
        if db < a.below:
            run += 1
            continue
        if run * 0.5 > a.longer:
            print(f"quiet {run * 0.5:.1f} s from {(i - run) * 0.5:.1f} s")
            bad += 1
        run = 0
    print("ok" if not bad else f"{bad} quiet stretches")


if __name__ == "__main__":
    main()
