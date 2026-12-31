"""Listens for the club's radio in a carrom film's sound: in each window the strongest pitched peak between
400 Hz and 2.4 kHz, how far it stands over the window's median (dB), and the note of Mohanam (Sa on D) it is
nearest, so a tune heard over the board's clicks shows as a run of named notes standing well clear.

    python3 tools/toys/carrom/radio.py <audio.wav> [from_s to_s] [window_s 0.085]
"""

import sys
import wave

import numpy as np

SA = 293.66
MOHANAM = [0, 2, 4, 7, 9]
NAMES = ["Sa", "Ri", "Ga", "Pa", "Dha"]


def note(f: float) -> str:
    semis = 12 * np.log2(f / SA)
    best = min(
        ((o, k) for o in range(-1, 4) for k in range(5)),
        key=lambda ok: abs(semis - (12 * ok[0] + MOHANAM[ok[1]])),
    )
    off = semis - (12 * best[0] + MOHANAM[best[1]])
    return f"{NAMES[best[1]]}{best[0]}{off:+.1f}"


def main() -> None:
    path = sys.argv[1]
    a = float(sys.argv[2]) if len(sys.argv) > 2 else 0.0
    b = float(sys.argv[3]) if len(sys.argv) > 3 else 1e9
    win = float(sys.argv[4]) if len(sys.argv) > 4 else 0.085
    with wave.open(path) as w:
        rate, ch, width = w.getframerate(), w.getnchannels(), w.getsampwidth()
        raw = w.readframes(w.getnframes())
    dtype = {2: np.int16, 4: np.int32}[width]
    x = np.frombuffer(raw, dtype=dtype).astype(np.float64).reshape(-1, ch).mean(axis=1)
    x /= float(np.iinfo(dtype).max)
    n = int(win * rate)
    freqs = np.fft.rfftfreq(n, 1 / rate)
    band = (freqs > 400) & (freqs < 2400)
    clear = 0
    total = 0
    t = a
    while t + win < min(b, len(x) / rate):
        seg = x[int(t * rate) : int(t * rate) + n] * np.hanning(n)
        spec = 20 * np.log10(np.abs(np.fft.rfft(seg)) + 1e-9)
        s = spec[band]
        k = int(np.argmax(s))
        over = s[k] - float(np.median(s))
        rms = 20 * np.log10(np.sqrt(np.mean(seg**2)) + 1e-9)
        f = float(freqs[band][k])
        total += 1
        clear += over > 25
        print(f"{t:6.2f}s  rms {rms:6.1f} dB  peak {f:7.1f} Hz {note(f):>8}  {over:5.1f} dB over")
        t += win
    print(f"{clear} of {total} windows with a pitched peak 25 dB over the rest")


if __name__ == "__main__":
    main()
