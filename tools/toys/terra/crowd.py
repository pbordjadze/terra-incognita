#!/usr/bin/env python3
"""See Terra's Earth crowded before the toys are built: about 130 lights more at the places the toys being made
are claimed for (crowd/places.txt: `<id> <lon> <lat> <a|t|m>`, a for alone, t for two, m for a group; the
places approximate), shown with every toy known (no new marks) and a few loved (the reader's gold line), at
the whole Earth, Europe and Japan near and far, and once as the first launch after an update that brought them
all (`update`: the new marks), then Tokyo's crowd touched until it fans out. Writes plans and plays them with
Terra's check (TERRA_CROWD, read only there: toys/terra/src/doors/crowd.rs); the pictures land in <out>.

    python3 tools/toys/assets.py terra --link
    (cd toys && cargo build --release -p terra --bin terra-check)
    python3 tools/toys/terra/crowd.py /tmp/crowd
    TERRA_DOZEN=1 python3 tools/toys/terra/crowd.py /tmp/dozen   (the day's bright dozen: doors/dozen.rs)
"""

import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
TERRA = ROOT / "toys" / "terra"
PLACES = Path(__file__).resolve().parent / "crowd" / "places.txt"
LOVED = [
    "murmuration",
    "bats",
    "quake",
    "scramble",
    "acquaalta",
    "strokkur",
    "minarets",
]


def plan(
    lon: float,
    lat: float,
    zoom: float,
    known: list[str],
    shots: list[dict],
    events: list[dict],
) -> dict:
    love = {"reaction": {"feel": "love", "laggy": False}}
    save = {
        "camera": {"lon": lon, "lat": lat, "zoom": zoom, "roll": 0.0},
        "known": known,
        "mapped": known,
        "introduced": True,
        "spun": True,
        "tally": {"toys": {k: love for k in LOVED}},
    }
    seconds = max(s["t"] for s in shots) + 0.5
    return {
        "_": "crowd study",
        "seconds": seconds,
        "fps": 10,
        "restore": json.dumps(save),
        "events": events,
        "shots": shots,
    }


def main() -> int:
    out = Path(sys.argv[1] if len(sys.argv) > 1 else "/tmp/crowd")
    out.mkdir(parents=True, exist_ok=True)
    # the lights on the Earth: every file of doors/ (places.rs, together.rs and the groups split from them)
    doors = TERRA / "src" / "doors"
    held = [
        name
        for file in sorted(doors.glob("*.rs"))
        for name in re.findall(r'id: "(\w+)"', file.read_text())
    ]
    every = held + [
        line.split()[0] for line in PLACES.read_text().splitlines() if line.strip()
    ]
    views = {
        "world-atlantic": (-20, 30, 1.0),
        "europe": (10, 48, 1.0),
        "europe-near": (5, 48, 2.6),
        "japan": (135, 30, 1.0),
        "japan-near": (137, 36, 3.0),
    }
    plans = {
        name: plan(*v, every, [{"t": 2.5, "name": name}], [])
        for name, v in views.items()
    }
    plans["update"] = plan(10, 30, 1.0, held, [{"t": 2.5, "name": "update"}], [])
    tokyo = [{"t": t, "tap": {"lonlat": [139.6, 35.75]}} for t in (1.0, 2.8, 4.2)]
    plans["tokyo"] = plan(
        137,
        36,
        3.0,
        every,
        [{"t": 0.9, "name": "tokyo-before"}, {"t": 5.8, "name": "tokyo-fan"}],
        tokyo,
    )
    env = dict(os.environ, TERRA_CROWD=str(PLACES))
    check = ROOT / "toys" / "target" / "release" / "terra-check"
    for name, p in plans.items():
        f = out / f"{name}.json"
        f.write_text(json.dumps(p))
        subprocess.run(
            [str(check), "play", str(f), str(out)],
            cwd=TERRA,
            env=env,
            check=True,
            stdout=subprocess.DEVNULL,
        )
        print(f"crowd: {out}/{name}*.png")
    return 0


if __name__ == "__main__":
    sys.exit(main())
