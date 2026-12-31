"""Measures a WAV of the Sea Organ: each window's strongest partials, the pitch they imply, level and peak.

Run: python3 tools/toys/seaorgan/listen.py <file.wav> [--window 1.2] [--from 0] [--onsets]
--onsets prints where the sound starts after silence (ms), for touch-to-sound timing.
--bands prints each window's energy in six bands (dB, the same arbitrary scale for every file), and their
means: the organ's stem against the sea's (examples/stems.rs) says whether the pipes are over the surf.
Standard library and numpy only.
"""

import argparse
import wave

import numpy as np


def read(path: str) -> tuple[np.ndarray, int]:
    with wave.open(path, "rb") as w:
        n, ch, rate = w.getnframes(), w.getnchannels(), w.getframerate()
        width = w.getsampwidth()
        raw = w.readframes(n)
    if width == 2:
        x = np.frombuffer(raw, dtype="<i2").astype(np.float64) / 32768.0
    elif width == 4:
        x = np.frombuffer(raw, dtype="<f4").astype(np.float64)
    else:
        raise SystemExit(f"{width}-byte samples not read")
    return x.reshape(-1, ch).mean(axis=1), rate


def peaks(seg: np.ndarray, rate: int, k: int = 6) -> list[tuple[float, float]]:
    n = 1 << int(np.ceil(np.log2(len(seg))))
    spec = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), n * 4))
    freqs = np.fft.rfftfreq(n * 4, 1 / rate)
    out: list[tuple[float, float]] = []
    s = spec.copy()
    for _ in range(k):
        i = int(np.argmax(s[: len(s) // 4]))
        if s[i] <= 0:
            break
        out.append((float(freqs[i]), float(20 * np.log10(s[i] + 1e-12))))
        lo, hi = max(0, i - 40), i + 40
        s[lo:hi] = 0
    return sorted(out)


BANDS = [(20, 150), (150, 300), (300, 700), (700, 1500), (1500, 4000), (4000, 8000)]


def bands(x: np.ndarray, rate: int, window: float) -> None:
    seg = int(rate * window)
    print("window " + " ".join(f"{lo}-{hi}".rjust(9) for lo, hi in BANDS))
    rows = []
    for i in range(0, len(x) - seg + 1, seg):
        s = np.abs(np.fft.rfft(x[i : i + seg] * np.hanning(seg))) ** 2
        f = np.fft.rfftfreq(seg, 1 / rate)
        row = [10 * np.log10(s[(f >= lo) & (f < hi)].sum() / seg + 1e-20) for lo, hi in BANDS]
        rows.append(row)
        print(f"{i / rate:5.1f}s " + " ".join(f"{v:9.1f}" for v in row))
    print("mean   " + " ".join(f"{v:9.1f}" for v in np.mean(rows, axis=0)))


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("wav")
    ap.add_argument("--window", type=float, default=1.2)
    ap.add_argument("--from", dest="start", type=float, default=0.0)
    ap.add_argument("--onsets", action="store_true")
    ap.add_argument("--bands", action="store_true")
    a = ap.parse_args()
    x, rate = read(a.wav)
    if a.bands:
        bands(x, rate, a.window)
        return
    print(f"{len(x) / rate:.2f} s at {rate} Hz, peak {np.max(np.abs(x)):.3f}")
    if a.onsets:
        env = np.convolve(np.abs(x), np.ones(48) / 48, mode="same")
        quiet = True
        for i in range(0, len(env), 24):
            if quiet and env[i] > 0.01:
                print(f"onset at {1000 * i / rate:.1f} ms")
                quiet = False
            elif not quiet and env[i] < 0.002:
                quiet = True
        return
    w = int(a.window * rate)
    t = a.start
    while int(t * rate) + w <= len(x):
        seg = x[int(t * rate) : int(t * rate) + w]
        rms = np.sqrt(np.mean(seg**2))
        ps = peaks(seg, rate)
        line = ", ".join(f"{f:.1f}Hz {d:.0f}" for f, d in ps)
        print(f"{t:6.2f}s rms {20 * np.log10(rms + 1e-12):6.1f} dB | {line}")
        t += a.window


if __name__ == "__main__":
    main()
