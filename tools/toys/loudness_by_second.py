"""A played plan's sound, second by second: the RMS level (dB full scale) of each second of its
`audio.wav`, to find where a toy's sound sags or jumps (the check's own loudness line is one number for
the whole plan). 16-bit or 32-bit float WAV, any channels.

    python3 tools/toys/loudness_by_second.py <out-dir>/audio.wav [--below -20]

`--below` marks the seconds quieter than that level.
"""

import argparse
import array
import math
import wave


def levels(path: str) -> list[float]:
    with wave.open(path) as w:
        n, ch, rate, width = w.getnframes(), w.getnchannels(), w.getframerate(), w.getsampwidth()
        raw = w.readframes(n)
    if width == 2:
        samples, scale = array.array("h", raw), 32768.0
    elif width == 4:
        samples, scale = array.array("f", raw), 1.0
    else:
        raise SystemExit(f"{path}: {width * 8}-bit samples are not read here")
    out = []
    per = rate * ch
    for s in range(n // rate):
        seg = samples[s * per : (s + 1) * per]
        rms = math.sqrt(sum((x / scale) ** 2 for x in seg) / max(len(seg), 1))
        out.append(20.0 * math.log10(rms + 1e-9))
    return out


def main() -> None:
    ap = argparse.ArgumentParser(description="Each second's RMS level of a played plan's audio.wav.")
    ap.add_argument("wav")
    ap.add_argument("--below", type=float, default=None)
    a = ap.parse_args()
    for s, db in enumerate(levels(a.wav)):
        mark = "  <" if a.below is not None and db < a.below else ""
        print(f"{s:4d} s  {db:6.1f} dB{mark}")


if __name__ == "__main__":
    main()
