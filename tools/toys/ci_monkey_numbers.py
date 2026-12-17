#!/usr/bin/env python3
"""The monkey's frame numbers from CI, per toy, against its lines: what a ratchet is moved by.

    python3 tools/toys/ci_monkey_numbers.py              # main's last 4 green Toys runs
    python3 tools/toys/ci_monkey_numbers.py --runs 6
    python3 tools/toys/ci_monkey_numbers.py 49756807414  # given runs

Reads each run's `Check <toy> on Linux` job logs through `gh api` (the `chaos: <toy>, seeds ...; budget
Budget { ... }` line and its `seed N: ... frames A ms typical, B ms 1 in 100, slowest C ms` lines), and
prints, for each toy, the median seed's 1 in 100 and slowest frame on every run (what the gate judges,
toy-kit `check_chaos.rs` › judge), the worst of them, its lines, and the share of the line the worst
used. A line the worst reading never came near is one to lower; one past 90% is a coin toss on a busy
runner. Terra's shards (`terra-1` ...) each run the monkey; only the one that does is counted.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys

REPO = "pbordjadze/terra-incognita"
BUDGET = re.compile(r"chaos: ([\w-]+), seeds .*frame_ms: ([\d.]+), spike_ms: ([\d.]+)")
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


def numbers(log: str) -> tuple[str, float, float, float, float] | None:
    """The first monkey run in a job's log (the gated one, before `--deep`): toy, lines, medians."""
    toy, lines, seeds = None, None, []
    for raw in log.splitlines():
        line = STAMP.sub("", raw)
        if toy is None:
            m = BUDGET.search(line)
            if m:
                toy, lines = m.group(1), (float(m.group(2)), float(m.group(3)))
            continue
        m = SEED.match(line)
        if m:
            seeds.append((float(m.group(2)), float(m.group(3))))
        elif seeds and not line.startswith("  "):
            break  # (a seed's indented lines, "the slowest frame came after", come between seeds)
    if toy is None or lines is None or not seeds:
        return None
    # (the gate's median: the upper middle, check_chaos.rs › judge)
    p99 = sorted(s[0] for s in seeds)[len(seeds) // 2]
    slow = sorted(s[1] for s in seeds)[len(seeds) // 2]
    return toy, lines[0], lines[1], p99, slow


def main() -> int:
    ap = argparse.ArgumentParser(description=(__doc__ or "").split("\n")[0])
    ap.add_argument(
        "run", nargs="*", type=int, help="run ids (default: main's last green)"
    )
    ap.add_argument("--runs", type=int, default=4)
    a = ap.parse_args()
    chosen = [(r, "") for r in a.run] or runs(a.runs)
    seen: dict[str, dict] = {}
    for run, sha in chosen:
        print(f"run {run} {sha}", file=sys.stderr)
        for job, _name in jobs(run):
            got = numbers(gh(f"repos/{REPO}/actions/jobs/{job}/logs"))
            if got is None:
                continue
            toy, frame, spike, p99, slow = got
            t = seen.setdefault(
                toy, {"frame": frame, "spike": spike, "p99": [], "slow": []}
            )
            # (runs come newest first: the lines shown are the newest run's, kept by setdefault)
            t["p99"].append(p99)
            t["slow"].append(slow)
    print(
        f"{'toy':14} {'1 in 100 (each run)':28} {'worst/line':>14} {'slowest (each run)':28} {'worst/line':>14}"
    )

    def share(k: str) -> float:
        t = seen[k]
        return max(max(t["p99"]) / t["frame"], max(t["slow"]) / t["spike"])

    for toy in sorted(seen, key=lambda k: -share(k)):
        t = seen[toy]
        p, s = max(t["p99"]), max(t["slow"])
        print(
            f"{toy:14} {' '.join(f'{x:.2f}' for x in t['p99']):28} "
            f"{p:6.2f}/{t['frame']:<4g} {100 * p / t['frame']:3.0f}% "
            f"{' '.join(f'{x:.0f}' for x in t['slow']):28} "
            f"{s:6.0f}/{t['spike']:<4g} {100 * s / t['spike']:3.0f}%"
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
