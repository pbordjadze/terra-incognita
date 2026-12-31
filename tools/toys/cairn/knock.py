#!/usr/bin/env python3
"""How loud a moment of a toy's film is, and how much of it is low: the peak (dBFS) of a window of a
check's audio.wav over the whole band and below a cutoff, so a knock's thud can be heard to be there.

    python3 tools/toys/cairn/knock.py <audio.wav> <from s> <to s> [--below 200]

For Cairn: the friend's stone sets down near 12.3 s of the gift plan (`toys/cairn/plans/gift.json`); its
knock should peak near -10 dBFS, nothing above -5, with its thud carrying the low end.
"""

import argparse
import wave

import numpy as np


def read(path: str) -> tuple[np.ndarray, int]:
    with wave.open(path, "rb") as w:
        rate, width, ch = w.getframerate(), w.getsampwidth(), w.getnchannels()
        raw = w.readframes(w.getnframes())
    if width == 2:
        x = np.frombuffer(raw, dtype="<i2").astype(np.float64) / 32768.0
    elif width == 4:
        x = np.frombuffer(raw, dtype="<f4").astype(np.float64)
    else:
        raise SystemExit(f"unsupported sample width {width}")
    return x.reshape(-1, ch).mean(axis=1), rate


def db(v: float) -> float:
    return 20.0 * np.log10(max(v, 1e-9))


def main() -> None:
    a = argparse.ArgumentParser(
        description="the peak of a window of a film's sound, and of its low end"
    )
    a.add_argument("wav")
    a.add_argument("start", type=float)
    a.add_argument("end", type=float)
    a.add_argument(
        "--below", type=float, default=200.0, help="the low band's cutoff (Hz)"
    )
    o = a.parse_args()
    x, rate = read(o.wav)
    seg = x[int(o.start * rate) : int(o.end * rate)]
    spec = np.fft.rfft(seg)
    freq = np.fft.rfftfreq(len(seg), 1.0 / rate)
    low = np.fft.irfft(np.where(freq < o.below, spec, 0.0), len(seg))
    at = o.start + int(np.argmax(np.abs(seg))) / rate
    print(f"peak {db(float(np.abs(seg).max())):.1f} dBFS at {at:.3f} s")
    print(f"below {o.below:.0f} Hz: peak {db(float(np.abs(low).max())):.1f} dBFS")


if __name__ == "__main__":
    main()
