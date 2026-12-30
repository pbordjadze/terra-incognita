"""Touch to sound for khoomei: for each finger down in a played plan, the ms until the touched harmonic's
band (the ground's: the undertone) stands 6 dB over the moment before, in a 6 ms window ending then.

    khoomei-check play tools/toys/khoomei/latency.json <out-dir>
    python3 tools/toys/khoomei/onset.py tools/toys/khoomei/latency.json <out-dir>/audio.wav [only-before-seconds]

The plan's own frame rate bounds what it can show: a 24 fps plan sees a touch up to 42 ms late.
"""

import json
import sys
import wave

import numpy as np

F0 = 164.8


def main() -> None:
    with open(sys.argv[1]) as f:
        plan = json.load(f)
    with wave.open(sys.argv[2]) as w:
        sr = w.getframerate()
        raw = w.readframes(w.getnframes())
        channels = w.getnchannels()
    a = np.frombuffer(raw, dtype=np.int16).reshape(-1, channels).mean(1) / 32768
    until = float(sys.argv[3]) if len(sys.argv) > 3 else 1e9
    height = plan["size"][1] / plan["ppp"]
    win = int(0.006 * sr)
    t_win = np.arange(win) / sr
    hann = np.hanning(win)

    def hz_at(y: float) -> tuple[float, bool]:
        yy = y / height
        if yy > 0.71:
            return F0 / 2, True
        n = 2.5 + (0.64 - yy) / (0.64 - 0.075) * 13
        return round(min(max(n, 2.2), 16)) * F0, False

    def band(j: int, f: float) -> float:
        seg = a[j : j + win] * hann
        return 20 * np.log10(abs(np.sum(seg * np.exp(-2j * np.pi * f * t_win))) + 1e-9)

    for e in plan["events"]:
        if "down" not in e or e["t"] >= until:
            continue
        t = e["t"]
        f, ground = hz_at(e["down"][1])
        i = int(t * sr)
        pre = band(i - win, f)
        onset = next(
            (
                ms
                for ms in range(100)
                if band(i + int(ms * sr / 1000) - win, f) > pre + 6
            ),
            None,
        )
        print(f"{t:6.2f}s {'ground' if ground else 'sky'} {f:5.0f} Hz +{onset} ms")


if __name__ == "__main__":
    main()
