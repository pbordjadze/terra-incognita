#!/usr/bin/env python3
"""Taiko's listening aid: the onsets in a check's audio.wav near given times, so a scripted tap's delay to its
sound can be read in milliseconds (painting-company row 217).

    python3 tools/toys/taiko/onsets.py <out-dir>/audio.wav 9.0 9.65 [...]

For each time, prints the first sample within 60 ms after it whose 1 ms envelope rises 12 dB over the 5 ms
before it, as a delay in ms (or "none"). Standard library only (wave, array).
"""
import array
import math
import sys
import wave


def envelope(path: str) -> tuple[list[float], int]:
    with wave.open(path, 'rb') as w:
        rate = w.getframerate()
        ch = w.getnchannels()
        data = array.array('h', w.readframes(w.getnframes()))
    mono = [abs(data[i]) + abs(data[i + 1]) if ch == 2 else abs(data[i]) for i in range(0, len(data) - ch + 1, ch)]
    win = max(1, rate // 1000)
    env = [max(mono[i:i + win]) / 65536.0 for i in range(0, len(mono), win)]
    return env, rate


def onset_after(env: list[float], t: float) -> float | None:
    start = int(t * 1000)
    for ms in range(start, min(start + 60, len(env))):
        before = max(env[max(0, ms - 5):ms] or [0.0]) + 1e-6
        if env[ms] > 1e-3 and 20 * math.log10(env[ms] / before) > 12:
            return ms - t * 1000
    return None


def main() -> None:
    env, _ = envelope(sys.argv[1])
    for a in sys.argv[2:]:
        d = onset_after(env, float(a))
        print(f'{a}: ' + ('none' if d is None else f'{d:.0f} ms'))


if __name__ == '__main__':
    main()
