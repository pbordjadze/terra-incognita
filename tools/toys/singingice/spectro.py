#!/usr/bin/env python3
"""Singing Ice's ears: a check run's audio.wav as a spectrogram PNG (log frequency, 20 Hz to 6 kHz) with the
loudness of each second along the bottom, to judge the ice's falling chirps without listening.

    python3 tools/toys/singingice/spectro.py <audio.wav> <out.png> [from_s to_s]
"""
import sys
import wave

import numpy as np
from PIL import Image, ImageDraw


def load(path: str) -> tuple[np.ndarray, int]:
    with wave.open(path) as w:
        raw = w.readframes(w.getnframes())
        width, chans, rate = w.getsampwidth(), w.getnchannels(), w.getframerate()
    if width == 2:
        d = np.frombuffer(raw, dtype=np.int16).astype(float) / 32768
    else:
        d = np.frombuffer(raw, dtype=np.float32).astype(float)
    return d.reshape(-1, chans)[:, 0], rate


def main() -> None:
    d, r = load(sys.argv[1])
    if len(sys.argv) > 4:
        d = d[int(float(sys.argv[3]) * r):int(float(sys.argv[4]) * r)]
    hop, n = 256, 8192
    win = np.hanning(n)
    frames = max(1, (len(d) - n) // hop)
    fq = np.fft.rfftfreq(n, 1 / r)
    rows = 300
    edges = np.geomspace(20, 6000, rows + 1)
    img = np.zeros((rows, frames))
    for i in range(frames):
        s = np.abs(np.fft.rfft(d[i * hop:i * hop + n] * win))
        for j in range(rows):
            m = (fq >= edges[j]) & (fq < edges[j + 1])
            # a row narrower than a bin (the low notes) reads its bin by interpolation, not as a gap
            img[rows - 1 - j, i] = s[m].max() if m.any() else np.interp(np.sqrt(edges[j] * edges[j + 1]), fq, s)
    db = 20 * np.log10(img + 1e-9)
    db = np.clip((db - db.max() + 70) / 70, 0, 1)
    pic = Image.fromarray((db * 255).astype(np.uint8)).resize((min(frames, 2400), rows * 2))
    out = Image.new('L', (pic.width, pic.height + 40))
    out.paste(pic, (0, 0))
    dr = ImageDraw.Draw(out)
    for s in range(int(len(d) / r) + 1):
        x = int(s * r / hop * pic.width / frames)
        seg = d[s * r:(s + 1) * r]
        rms = 20 * np.log10(np.sqrt((seg ** 2).mean()) + 1e-9) if len(seg) else -99
        dr.line([(x, pic.height), (x, pic.height + 8)], fill=255)
        dr.text((x + 2, pic.height + 12), f'{s}s {rms:.0f}', fill=255)
    for f in (50, 100, 200, 500, 1000, 2000, 5000):
        y = int((1 - np.log(f / 20) / np.log(6000 / 20)) * pic.height)
        dr.text((2, y), str(f), fill=180)
    out.save(sys.argv[2])


if __name__ == '__main__':
    main()
