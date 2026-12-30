#!/usr/bin/env python3
"""Look at a toy's audio.wav: a spectrogram PNG (log frequency, 50 Hz to 8 kHz) and a loudness line every
50 ms, and the onset after each given time (ms from a tap to the sound rising 20 dB over what was before).

Run: python3 tools/toys/echowand/listen.py <audio.wav> <out.png> [--taps 9.0,9.4,...]
Needs numpy and Pillow only (painting-company row 217: builders listen with what the VM has).
"""

import argparse
import wave

import numpy as np
from PIL import Image


def read(path):
    with wave.open(path) as w:
        n, ch, sr, sw = (
            w.getnframes(),
            w.getnchannels(),
            w.getframerate(),
            w.getsampwidth(),
        )
        raw = w.readframes(n)
    x = (
        np.frombuffer(raw, dtype=np.int16 if sw == 2 else np.float32)
        .reshape(-1, ch)
        .astype(float)
    )
    if sw == 2:
        x /= 32768.0
    return x.mean(1), sr


def spectrogram(m, sr, out, hop=0.01, n=4096):
    h = int(hop * sr)
    cols = []
    win = np.hanning(n)
    for i in range(0, len(m) - n, h):
        cols.append(np.abs(np.fft.rfft(m[i : i + n] * win)))
    s = np.array(cols).T
    f = np.fft.rfftfreq(n, 1 / sr)
    rows = 400
    fr = 50.0 * (8000.0 / 50.0) ** (np.arange(rows)[::-1] / (rows - 1))
    idx = np.clip(np.searchsorted(f, fr), 0, len(f) - 1)
    db = 20 * np.log10(s[idx] + 1e-9)
    db = np.clip((db - db.max() + 80) / 80, 0, 1)
    Image.fromarray((db * 255).astype(np.uint8)).save(out)


def onsets(m, sr, taps):
    out = []
    for t in taps:
        i = int(t * sr)
        before = np.sqrt((m[max(0, i - int(0.05 * sr)) : i] ** 2).mean()) + 1e-6
        k = int(0.001 * sr)
        for j in range(i, min(len(m) - k, i + int(0.3 * sr)), k):
            if np.sqrt((m[j : j + k] ** 2).mean()) > 10 * before:
                out.append((t, (j - i) / sr * 1000))
                break
        else:
            out.append((t, None))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("wav")
    ap.add_argument("png")
    ap.add_argument("--taps", default="")
    a = ap.parse_args()
    m, sr = read(a.wav)
    spectrogram(m, sr, a.png)
    win = int(0.05 * sr)
    env = [
        20 * np.log10(np.sqrt((m[i : i + win] ** 2).mean()) + 1e-9)
        for i in range(0, len(m) - win, win)
    ]
    print("dB every 50 ms:", " ".join(f"{e:.0f}" for e in env))
    if a.taps:
        for t, ms in onsets(m, sr, [float(x) for x in a.taps.split(",")]):
            print(f"tap {t:.2f} s: sound rises after {ms} ms")


if __name__ == "__main__":
    main()
