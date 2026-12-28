#!/usr/bin/env python3
"""The monkey's frame numbers from CI, per toy, against its lines: what a ratchet is moved by.

    python3 tools/toys/ci_monkey_numbers.py              # main's last 4 green Toys runs
    python3 tools/toys/ci_monkey_numbers.py --runs 6
    python3 tools/toys/ci_monkey_numbers.py 49756807414  # given runs
    python3 tools/toys/ci_monkey_numbers.py --warming    # the openings and warming slices instead

Reads each run's `Check <toy> on Linux` job logs through `gh api` (the `chaos: <toy>, seeds ...; budget
Budget { ... }` line and its `seed N: ... frames A ms typical, B ms 1 in 100, slowest C ms` lines), and
prints, for each toy, the median seed's 1 in 100 and slowest frame on every run (what the gate judges,
toy-kit `check_chaos.rs` › judge), the worst of them, its lines, and the share of the line the worst
used. A line the worst reading never came near is one to lower; one past 90% is a coin toss on a busy
runner. `--warming` prints instead each toy's opening (`Toy::new`) and longest warming slice, which the gate
judges on the worst seed, not the median, so they are the lines a busy runner trips most. Terra's shards (`terra-1` ...) each run the monkey; only the one that does is counted.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from typing import NamedTuple

REPO = "pbordjadze/terra-incognita"
BUDGET = re.compile(
    r"chaos: ([\w-]+), seeds .*open_ms: ([\d.]+), slice_ms: ([\d.]+), frame_ms: ([\d.]+), spike_ms: ([\d.]+)"
)
WARMING = re.compile(
    r"^seed \d+: .*; open ([\d.]+) ms, \d+ warming slices \(longest ([\d.]+) ms\)"
)
SEED = re.compile(
    r"^seed \d+: \d+ frames, .* frames ([\d.]+) ms typical, ([\d.]+) ms 1 in 100, slowest ([\d.]+) ms"
)
STAMP = re.compile(r"^\d{4}-\d\d-\d\dT[\d:.]+Z ")


def gh(path: str) -> str:
    return subprocess.run(
        ["gh", "api", path], check=True, capture_output=True, text=True
    ).stdout


def runs(n: int) -> list[tuple[int, str]]:
    out = json.loads(
        gh(
            f"repos/{REPO}/actions/workflows/toys.yml/runs"
            f"?branch=main&status=success&per_page={n}"
        )
    )
    return [(r["id"], r["head_sha"][:8]) for r in out["workflow_runs"][:n]]


def jobs(run: int) -> list[tuple[int, str]]:
    found, page = [], 1
    while True:
        out = json.loads(
            gh(f"repos/{REPO}/actions/runs/{run}/jobs?per_page=100&page={page}")
        )
        found += [
            (j["id"], j["name"])
            for j in out["jobs"]
            if j["name"].startswith("Check ") and j["name"].endswith(" on Linux")
        ]
        if len(out["jobs"]) < 100:
            return found
        page += 1


class Numbers(NamedTuple):
    """One job's gated monkey run: its lines, and what the gate judged against each."""

    toy: str
    open_line: float
    slice_line: float
    frame: float
    spike: float
    p99: float  # the median seed's 1 in 100
    slow: float  # the median seed's slowest frame
    open_ms: float  # the worst seed's opening
    slice_ms: float  # the worst seed's longest warming slice


def numbers(log: str) -> Numbers | None:
    """The first monkey run in a job's log (the gated one, before `--deep`): toy, lines, medians."""
    toy, lines, seeds, warming = None, None, [], []
    for raw in log.splitlines():
        line = STAMP.sub("", raw)
        if toy is None:
            m = BUDGET.search(line)
            if m:
                toy = m.group(1)
                lines = [float(m.group(i)) for i in range(2, 6)]
            continue
        m = SEED.match(line)
        if m:
            seeds.append((float(m.group(2)), float(m.group(3))))
            w = WARMING.match(line)
            if w:
                warming.append((float(w.group(1)), float(w.group(2))))
        elif seeds and not line.startswith("  "):
            break  # (a seed's indented lines, "the slowest frame came after", come between seeds)
    if toy is None or lines is None or not seeds:
        return None
    # (the gate's median: the upper middle, check_chaos.rs › judge; opening and slices on the worst seed)
    p99 = sorted(s[0] for s in seeds)[len(seeds) // 2]
    slow = sorted(s[1] for s in seeds)[len(seeds) // 2]
    open_ms = max((w[0] for w in warming), default=0.0)
    slice_ms = max((w[1] for w in warming), default=0.0)
    open_line, slice_line, frame, spike = lines
    return Numbers(
        toy, open_line, slice_line, frame, spike, p99, slow, open_ms, slice_ms
    )


def table(
    seen: dict[str, dict],
    keys: tuple[str, str],
    lines: tuple[str, str],
    fmts: tuple[str, str] = (".2f", ".0f"),
) -> None:
    """Each toy's two readings on every run, the worst against its line, the toys nearest a line first."""
    names = {
        "p99": "1 in 100",
        "slow": "slowest",
        "open": "opening",
        "slice": "longest slice",
    }
    print(
        f"{'toy':14} {names[keys[0]] + ' (each run)':28} {'worst/line':>14} "
        f"{names[keys[1]] + ' (each run)':28} {'worst/line':>14}"
    )

    def share(k: str) -> float:
        t = seen[k]
        return max(max(t[keys[i]]) / t[lines[i]] for i in (0, 1))

    for toy in sorted(seen, key=lambda k: -share(k)):
        t = seen[toy]
        cells = []
        for i, fmt in enumerate(fmts):
            worst, line = max(t[keys[i]]), t[lines[i]]
            cells.append(
                f"{' '.join(format(x, fmt) for x in t[keys[i]]):28} "
                f"{worst:6.{fmt[1]}f}/{line:<4g} {100 * worst / line:3.0f}%"
            )
        print(f"{toy:14} {cells[0]} {cells[1]}")


def main() -> int:
    ap = argparse.ArgumentParser(description=(__doc__ or "").split("\n")[0])
    ap.add_argument(
        "run", nargs="*", type=int, help="run ids (default: main's last green)"
    )
    ap.add_argument("--runs", type=int, default=4)
    ap.add_argument(
        "--warming",
        action="store_true",
        help="the openings and longest warming slices (judged on the worst seed)",
    )
    a = ap.parse_args()
    chosen = [(r, "") for r in a.run] or runs(a.runs)
    seen: dict[str, dict] = {}
    for run, sha in chosen:
        print(f"run {run} {sha}", file=sys.stderr)
        for job, _name in jobs(run):
            got = numbers(gh(f"repos/{REPO}/actions/jobs/{job}/logs"))
            if got is None:
                continue
            # (runs come newest first: the lines shown are the newest run's, kept by setdefault)
            t = seen.setdefault(
                got.toy,
                {
                    "frame": got.frame,
                    "spike": got.spike,
                    "open_line": got.open_line,
                    "slice_line": got.slice_line,
                    "p99": [],
                    "slow": [],
                    "open": [],
                    "slice": [],
                },
            )
            t["p99"].append(got.p99)
            t["slow"].append(got.slow)
            t["open"].append(got.open_ms)
            t["slice"].append(got.slice_ms)
    if a.warming:
        table(seen, ("open", "slice"), ("open_line", "slice_line"), (".1f", ".1f"))
    else:
        table(seen, ("p99", "slow"), ("frame", "spike"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
