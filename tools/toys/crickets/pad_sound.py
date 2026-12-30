#!/usr/bin/env python3
"""Renders what one phone in Crickets' room plan sounds (the check records only the screen's sound): its own
cricket's chirp at each of its taps, made as `toys/crickets/src/sound.rs` makes it (a pure sine at the tone
for the night's temperature plus 25 Hz, in five or eight rounded pulses grouped 2, 3, 3 at the pulses' rate,
amplitude 0.5, through the 1.25 gain and soft clip), into a stereo WAV to mix beside the screen's sound.

    python3 tools/toys/crickets/pad_sound.py <room.json> <pad index from 1> <out.wav>

A re-rendering of the synth's formula outside the toy (no optical track's hiss or 7 kHz roll-off), for the
evidence only; keep the constants in step with sound.rs and chorus.rs.
"""

import json
import math
import random
import sys
import wave

import numpy as np

SR = 48000
DUSK_F, LATE_F, NIGHT_S = 76.0, 56.0, 120.0


def air(t: float) -> float:
    return LATE_F + (DUSK_F - LATE_F) * math.exp(-2.6 * min(t / NIGHT_S, 1.0))


def dolbear(f: float) -> float:
    return max(40.0 + 4.0 * (f - 50.0), 40.0)


def chirp(pulses: int, rate: float, tone: float) -> np.ndarray:
    p = 1.0 / max(rate, 5.0)

    def start(i: int) -> float:
        groups = 0.0 if i <= 1 else (1.0 if i <= 4 else 2.0)
        return i * p + groups * p * 0.45

    n = int((start(pulses - 1) + p * 0.7) * SR) + 1
    t = np.arange(n) / SR
    env = np.zeros(n)
    for i in range(pulses):
        u = (t - start(i)) / (p * 0.62)
        on = (u >= 0) & (u < 1)
        e = np.where(u < 0.3, u / 0.3, (1 - u) / 0.7)
        e = 0.5 - 0.5 * np.cos(np.clip(e, 0, 1) * math.pi)
        env = np.where(on, e, env)
    hz = tone * (1 - 0.01 * env)
    ph = np.cumsum(hz) / SR
    return np.sin(2 * math.pi * ph) * env * 0.5


def main() -> None:
    plan, k, out = sys.argv[1], int(sys.argv[2]), sys.argv[3]
    with open(plan) as f:
        whole = json.load(f)
    pad, seconds = whole["pads"][k - 1], whole["seconds"]
    mix = np.zeros(int(seconds * SR) + SR)
    rng = random.Random(k)
    for e in pad["events"]:
        if e.get("tap") != "me":
            continue
        t = e["t"]
        f = air(t)
        c = chirp(
            8 if rng.random() < 0.6 else 5,
            52 * dolbear(f) / dolbear(77),
            min(max(2700 + 9 * (f - 77), 2300), 3000) + 25,
        )
        i = int(t * SR)
        mix[i : i + len(c)] += c[: len(mix) - i]
    y = mix * 1.25
    y = y / (1 + np.abs(y))
    pcm = (np.clip(y, -1, 1) * 32767).astype("<i2")
    with wave.open(out, "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(np.repeat(pcm, 2).tobytes())


if __name__ == "__main__":
    main()
