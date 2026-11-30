#!/usr/bin/env python3
"""Acqua Alta's ears: a check plan's `audio.wav` drawn as a spectrogram (log frequency, 40 Hz to 8 kHz) over
its loudness each tenth of a second, to see what sounds when (the sirens' tones, the piano, the wind machine
answering a held finger) without listening.

    python3 tools/toys/acquaalta/listen.py <audio.wav> <out.png> [--mark 3.0 8.0]

`--mark` draws a line at each given second (a touch's start and end, say).
"""

import argparse
import wave
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw


def read(path: Path) -> tuple[np.ndarray, int]:
    with wave.open(str(path)) as w:
        rate, n, ch, width = (
            w.getframerate(),
            w.getnframes(),
            w.getnchannels(),
            w.getsampwidth(),
        )
        raw = w.readframes(n)
    if width == 2:
        x = np.frombuffer(raw, dtype="<i2").astype(np.float32) / 32768.0
    else:
        x = np.frombuffer(raw, dtype="<f4").astype(np.float32)
    return x.reshape(-1, ch).mean(axis=1), rate


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("wav", type=Path)
    ap.add_argument("out", type=Path)
    ap.add_argument("--mark", type=float, nargs="*", default=[])
    args = ap.parse_args()
    x, rate = read(args.wav)
    hop, size = rate // 100, 4096
    frames = max(1, (len(x) - size) // hop)
    win = np.hanning(size).astype(np.float32)
    freqs = np.fft.rfftfreq(size, 1.0 / rate)
    rows = 300
    edges = np.geomspace(40.0, 8000.0, rows + 1)
    idx = np.searchsorted(freqs, edges)
    img = np.zeros((rows, frames), dtype=np.float32)
    for f in range(frames):
        s = np.abs(np.fft.rfft(x[f * hop : f * hop + size] * win))
        for r in range(rows):
            a, b = idx[r], max(idx[r + 1], idx[r] + 1)
            img[rows - 1 - r, f] = s[a:b].max()
    db = 20 * np.log10(img + 1e-6)
    db = np.clip((db - (db.max() - 70.0)) / 70.0, 0, 1)
    pic = Image.fromarray((db**1.4 * 255).astype(np.uint8)).convert("RGB")
    loud = Image.new("RGB", (frames, 80))
    d = ImageDraw.Draw(loud)
    for f in range(0, frames, 10):
        seg = x[f * hop : f * hop + rate // 10]
        level = 20 * np.log10(np.sqrt((seg**2).mean()) + 1e-6)
        h = int(np.clip((level + 60) / 60, 0, 1) * 78)
        d.rectangle((f, 79 - h, f + 9, 79), fill=(200, 160, 60))
    out = Image.new("RGB", (frames, rows + 80))
    out.paste(pic, (0, 0))
    out.paste(loud, (0, rows))
    d = ImageDraw.Draw(out)
    for s in range(int(len(x) / rate) + 1):
        d.line((s * 100, rows + 70, s * 100, rows + 79), fill=(255, 255, 255))
    for m in args.mark:
        d.line((m * 100, 0, m * 100, rows + 79), fill=(255, 60, 60))
    for hz in (100, 440, 1000, 4000):
        y = rows - 1 - int(np.searchsorted(edges, hz))
        d.text((2, y - 6), f"{hz}", fill=(120, 200, 255))
    out.save(args.out)
    print(f"{args.out}: {len(x) / rate:.1f} s")


if __name__ == "__main__":
    main()
