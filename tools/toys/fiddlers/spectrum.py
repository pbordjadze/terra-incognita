#!/usr/bin/env python3
"""How much of Fiddlers' sound is its notes: of a check run's audio.wav, the share of the energy near the seats'
glass notes (each seat's pitch, its octave below and its fifth and octave above) against the share above 3 kHz
(the shrimp's crackle, the ticks and the tape's hiss), over the whole run and second by second.

    python3 tools/toys/fiddlers/spectrum.py <audio.wav> [--every 5]

Run after `fiddlers-check play <plan> <out>`; a sound carried by its glass and bars has most of its energy in
the notes and little above 3 kHz.
"""

import argparse
import wave

import numpy as np

# each seat's glass (Hz), as sound.rs's GLASS
GLASS = [523.25, 587.33, 659.25, 783.99, 880.0, 1046.5]


def read(path: str) -> tuple[np.ndarray, int]:
    with wave.open(path, 'rb') as w:
        rate = w.getframerate()
        ch = w.getnchannels()
        width = w.getsampwidth()
        raw = w.readframes(w.getnframes())
    if width == 2:
        x = np.frombuffer(raw, dtype='<i2').astype(np.float64) / 32768.0
    elif width == 4:
        x = np.frombuffer(raw, dtype='<f4').astype(np.float64)
    else:
        raise SystemExit(f'{width}-byte samples: not read')
    return x.reshape(-1, ch).mean(axis=1), rate


def shares(x: np.ndarray, rate: int) -> tuple[float, float]:
    """(notes, highs): the shares of x's energy near the notes and above 3 kHz."""
    spec = np.abs(np.fft.rfft(x * np.hanning(len(x)))) ** 2
    hz = np.fft.rfftfreq(len(x), 1.0 / rate)
    total = spec.sum() + 1e-12
    near = np.zeros_like(hz, dtype=bool)
    for g in GLASS:
        for k in (0.5, 1.0, 1.5, 2.0):
            near |= np.abs(hz - g * k) < g * k * 0.03
    return float(spec[near].sum() / total), float(spec[hz > 3000].sum() / total)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument('wav')
    ap.add_argument('--every', type=float, default=5.0, help='seconds a line')
    a = ap.parse_args()
    x, rate = read(a.wav)
    notes, highs = shares(x, rate)
    print(f'whole run: {notes:.0%} near the notes, {highs:.0%} above 3 kHz')
    step = int(a.every * rate)
    for i in range(0, len(x) - step + 1, step):
        n, h = shares(x[i:i + step], rate)
        rms = float(np.sqrt(np.mean(x[i:i + step] ** 2)))
        print(f'{i / rate:6.1f} s  notes {n:4.0%}  highs {h:4.0%}  rms {20 * np.log10(rms + 1e-9):6.1f} dBFS')


if __name__ == '__main__':
    main()
