"""Times a Tigerfish plan's taps the way a reader's would fall: a "lead" tap when the fish is ready and a
swallow can be met (so it catches), a "wide" tap when the fish is ready (so it visibly misses).

A plan's taps are at fixed times, and since a leap spends the fish (a miss leaves it winded) and swallows
can be reached only while they dip to drink, taps at evenly spaced times mostly fall while the fish can't
leap or no bird is low: a film of a player who can't play. This plays the plan headless with the toy's
trace on (TIGERFISH_TRACE), tap by tap, moving each one to the earliest time from its own on that works.

    python3 tools/toys/tigerfish/plan_times.py toys/tigerfish/plans/start.json [--write]

Without --write it prints the times found; with it, it rewrites the plan's events (and nothing else).
Run it after any change to the hunt; it builds the check binary first.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parents[3]
TRACE = re.compile(r"^trace ([0-9.]+) (\w+)(.*)$")


def check_binary() -> Path:
    toys = HERE / "toys"
    subprocess.run(
        [
            "cargo",
            "build",
            "--release",
            "-q",
            "-p",
            "tigerfish",
            "--bin",
            "tigerfish-check",
        ],
        cwd=toys,
        check=True,
    )
    target = Path(os.environ.get("CARGO_TARGET_DIR", toys / "target"))
    return target / "release" / "tigerfish-check"


def trace(binary: Path, plan: dict[str, object]) -> list[tuple[float, str, str]]:
    """The plan played small and silent: every (time, event, rest) of the trace."""
    small = dict(plan, size=[393, 852], ppp=1, shots=[], audio=False)
    small.pop("film", None)
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "plan.json"
        path.write_text(json.dumps(small))
        out = subprocess.run(
            [str(binary), "play", str(path), str(Path(tmp) / "out")],
            capture_output=True,
            text=True,
            env=dict(os.environ, TIGERFISH_TRACE="1"),
            check=True,
        )
    lines: list[tuple[float, str, str]] = []
    for line in out.stderr.splitlines():
        m = TRACE.match(line)
        if m:
            lines.append((float(m.group(1)), m.group(2), m.group(3)))
    return lines


def works(lines: list[tuple[float, str, str]], at: float, kind: str) -> bool:
    """Whether the tap at `at` leapt, and (a lead) caught or (wide) missed before anything else."""
    # (the touch lands on the frame before its time: a film frame is 1/24 s)
    after = [x for x in lines if x[0] >= at - 0.045]
    taps = [x for x in after if x[1] == "Tap"]
    if not taps or "ready: true" not in taps[0][2]:
        return False
    for _, name, _ in after[1:]:
        if name in ("Catch", "Miss"):
            return (name == "Catch") == (kind == "lead")
        if name == "Tap":
            return False
    return False


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("plan")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--last", type=float, default=45.0, help="no tap after this (s)")
    a = ap.parse_args()
    path = Path(a.plan)
    plan = json.loads(path.read_text())
    events: list[dict[str, object]] = plan["events"]
    binary = check_binary()
    done: list[dict[str, object]] = []
    t = 0.0
    for e in events:
        kind = str(e["tap"])
        # the first tap keeps its time as the earliest (it starts the round); each after, 0.6 s on
        start = t + 0.6 if done else float(str(e["t"]))
        found = None
        k = 0
        while start + 0.1 * k <= a.last and k <= 40:
            at = round(start + 0.1 * k, 2)
            trial = dict(
                plan,
                events=[*done, dict(e, t=at)],
                seconds=min(at + 3.0, plan["seconds"]),
            )
            if works(trace(binary, trial), at, kind):
                found = at
                break
            k += 1
        if found is None:
            print(f"{kind} after {start:.2f}: no time works; dropped")
            continue
        print(f"{kind} {found:.2f}")
        done.append(dict(e, t=found))
        t = found
    if a.write:
        plan["events"] = done
        text = json.dumps(plan)
        path.write_text(text + "\n")
        print(f"wrote {len(done)} taps to {path}")


if __name__ == "__main__":
    main()
