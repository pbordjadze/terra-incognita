#!/usr/bin/env python3
"""Listen to a Nyunga plan's sound as well as a machine can: a spectrogram, onsets, buzz and level.

Usage: python3 tools/toys/nyunga/listen.py <out-dir>/audio.wav [--png spec.png] [--taps 5.0,5.3]
       [--base <the same plan without its taps>/audio.wav]

Prints each second's RMS, the onsets found (a rise in high-band energy), how much energy sits above
2 kHz (the bottle tops' buzz) and, for each --taps time, the delay to the first onset after it (ms). With --base (the same plan played
without the taps: the check is deterministic, so the difference is exactly what the taps added), the delay
is to the first sample the taps changed by more than -50 dBFS.
"""

import argparse
import wave

import numpy as np


def read(path: str) -> tuple[np.ndarray, int]:
    with wave.open(path, "rb") as w:
        rate = w.getframerate()
        ch = w.getnchannels()
        width = w.getsampwidth()
        raw = w.readframes(w.getnframes())
    if width == 2:
        x = np.frombuffer(raw, dtype="<i2").astype(np.float64) / 32768.0
    else:
        x = np.frombuffer(raw, dtype="<f4").astype(np.float64)
    return x.reshape(-1, ch).mean(axis=1), rate


def spectrum(x: np.ndarray, rate: int, hop: int = 256, n: int = 2048) -> np.ndarray:
    win = np.hanning(n)
    frames = [x[i : i + n] * win for i in range(0, len(x) - n, hop)]
    return np.abs(np.fft.rfft(np.array(frames), axis=1))


def onsets(x: np.ndarray, rate: int) -> list[float]:
    hop = 64
    # a pluck's nail flick and attack: energy above 1.5 kHz rising sharply
    b = np.diff(x, prepend=0.0)
    e = np.array([np.sum(b[i : i + hop] ** 2) for i in range(0, len(b) - hop, hop)])
    e = np.log10(e + 1e-12)
    out: list[float] = []
    last = -1.0
    for i in range(4, len(e)):
        t = i * hop / rate
        if e[i] - e[i - 4 : i].min() > 0.8 and t - last > 0.05:
            out.append(t)
            last = t
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("wav")
    ap.add_argument("--png")
    ap.add_argument("--taps", default="")
    ap.add_argument("--base")
    a = ap.parse_args()
    x, rate = read(a.wav)
    for s in range(int(len(x) / rate)):
        seg = x[s * rate : (s + 1) * rate]
        print(f"{s:3d}s rms {20 * np.log10(np.sqrt(np.mean(seg**2)) + 1e-9):6.1f} dB")
    sp = spectrum(x, rate)
    f = np.fft.rfftfreq(2048, 1 / rate)
    pw = sp**2
    hi = pw[:, f > 2000].sum() / max(pw.sum(), 1e-9)
    print(f"share of the power above 2 kHz: {hi:.3f}")
    on = onsets(x, rate)
    print(f"{len(on)} onsets; first {', '.join(f'{t:.3f}' for t in on[:12])}")
    if len(on) > 2:
        d = np.diff(on)
        print(f"onset spacing median {np.median(d) * 1000:.0f} ms")
    for tap in [float(t) for t in a.taps.split(",") if t]:
        after = [t for t in on if t >= tap - 0.002]
        if after:
            print(f"tap {tap:.3f}: first onset after it {1000 * (after[0] - tap):.1f} ms")
    if a.base:
        b, _ = read(a.base)
        n = min(len(b), len(x))
        d = np.abs(x[:n] - b[:n])
        for tap in [float(t) for t in a.taps.split(",") if t]:
            i0 = int(tap * rate)
            hit = np.nonzero(d[i0 : i0 + rate] > 10 ** (-50 / 20))[0]
            if len(hit):
                print(f"tap {tap:.3f}: the sound changes {1000 * hit[0] / rate:.1f} ms after it")
    if a.png:
        from PIL import Image

        s = 20 * np.log10(sp[:, f < 8000].T + 1e-6)
        s = np.clip((s - s.max() + 50) / 50, 0, 1)[::-1]
        Image.fromarray((s * 255).astype(np.uint8)).resize((1200, 400)).save(a.png)


if __name__ == "__main__":
    main()
