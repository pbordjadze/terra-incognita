"""Finds the quiet stretches in a Honeyguide plan's sound (the feast's hush, critic round 2).

Run from the repository root, with the check built:
    python3 tools/toys/honeyguide/quiet.py <check-binary> <plan.json> [--floor -45] [--friend]

It copies the plan without its film and shots (sound only, so it is quick), plays it into a scratch
directory, and prints the level of each half second (RMS, dBFS) and every stretch under the floor; with
--friend it measures the friend's phone's sound too. It exits 1 if any stretch is under the floor.
"""

import argparse
import json
import math
import struct
import subprocess
import sys
import tempfile
import wave
from pathlib import Path


def levels(path: Path, win: float = 0.5) -> list[float]:
    with wave.open(str(path)) as w:
        ch, rate, n = w.getnchannels(), w.getframerate(), w.getnframes()
        width = w.getsampwidth()
        raw = w.readframes(n)
    if width == 4:
        xs = struct.unpack(f"<{n * ch}f", raw)
    else:
        xs = [v / 32768.0 for v in struct.unpack(f"<{n * ch}h", raw)]
    step = int(win * rate) * ch
    out = []
    for i in range(0, len(xs) - step + 1, step):
        seg = xs[i : i + step]
        rms = math.sqrt(sum(v * v for v in seg) / len(seg))
        out.append(20 * math.log10(max(rms, 1e-9)))
    return out


def strip(plan: dict) -> dict:
    plan = dict(plan)
    plan.pop("film", None)
    plan["shots"] = []
    plan["audio"] = True
    if isinstance(plan.get("friend"), dict):
        f = dict(plan["friend"])
        f.pop("film", None)
        f["shots"] = []
        f["audio"] = True
        plan["friend"] = f
    return plan


def report(name: str, lv: list[float], floor: float, win: float = 0.5) -> bool:
    print(f"{name}: " + " ".join(f"{v:.0f}" for v in lv))
    bad = [i for i, v in enumerate(lv) if v < floor]
    for i in bad:
        print(f"  under {floor} dB at {i * win:.1f}-{(i + 1) * win:.1f} s: {lv[i]:.1f}")
    print(f"  quietest {min(lv):.1f} dB at {lv.index(min(lv)) * win:.1f} s")
    return not bad


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("check")
    ap.add_argument("plan")
    ap.add_argument("--floor", type=float, default=-45.0)
    ap.add_argument("--friend", action="store_true")
    a = ap.parse_args()
    plan = strip(json.loads(Path(a.plan).read_text()))
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / "plan.json"
        p.write_text(json.dumps(plan))
        out = Path(d) / "out"
        subprocess.run([a.check, "play", str(p), str(out)], check=True, stdout=subprocess.DEVNULL)
        ok = report("this phone", levels(out / "audio.wav"), a.floor)
        if a.friend:
            ok = report("the friend", levels(out / "friend" / "audio.wav"), a.floor) and ok
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
