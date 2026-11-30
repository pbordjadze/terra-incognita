#!/usr/bin/env python3
"""Acqua Alta's tide: the sea at the mouth of Venice's lagoon through the week of November 12, 2019, the week
of the second-highest water since 1872, every five minutes, with its astronomical tide fitted out of it.

    python3 tools/toys/acquaalta/tide.py [--cache <dir>]

Writes toys/acquaalta/data/tide.bin. Never hand-edit it; rebuild.

The source: ISPRA's tide gauge of the Rete Mareografica Nazionale at Venice (the inlet of the Lido; IOC
code VE19), 5-minute values for all of November 2019, as EMODnet Physics serves them
(ERDDAP dataset ERD_EP_SLEV_NRT_5m, licence CC BY-SA). Levels in cm on the zero of Punta della Salute
(ZMPS, 1897) as the gauge reports them; the city's own gauge at Punta della Salute is not served under an
open licence, so the toy carries the sea at the inlet and lets the lagoon follow it (toys/acquaalta/src/tide.rs).

The astronomical tide: a least-squares fit to the month of seven constituents (M2, S2, N2, K2, K1, O1, M4)
and a mean. What is left over is the sea the weather made: the sirocco's surge and the Adriatic's seiche.

tide.bin, little endian:
  u32 magic 0x41435141 ('AQCA'), u32 n, f32 step (minutes), f32 start (minutes after 2019-11-12 00:00 CET)
  f32 sea[n]    the gauge, cm on ZMPS (gaps filled linearly)
  f32 astro[n]  the fitted astronomical tide plus the month's mean, cm on ZMPS
"""

import argparse
import csv
import datetime as dt
import io
import struct
import urllib.request
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / "toys" / "acquaalta" / "data" / "tide.bin"
URL = (
    "https://erddap.emodnet-physics.eu/erddap/tabledap/ERD_EP_SLEV_NRT_5m.csv?time,SLEV"
    "&PLATFORMCODE=%22VE19%22&time%3E=2019-11-01T00:00:00Z&time%3C=2019-12-01T00:00:00Z"
)
# constituents' speeds, degrees an hour (Schureman)
SPEEDS = {
    "M2": 28.9841042,
    "S2": 30.0,
    "N2": 28.4397295,
    "K2": 30.0821373,
    "K1": 15.0410686,
    "O1": 13.9430356,
    "M4": 57.9682084,
}
CET = dt.timezone(dt.timedelta(hours=1))
EPOCH = dt.datetime(2019, 11, 12, 0, 0, tzinfo=CET)
# the week the toy plays: from the afternoon of the 12th to noon on the 18th, local time
FROM_MIN = 12 * 60
TO_MIN = 6 * 24 * 60 + 12 * 60
STEP = 5


def fetch(cache: Path | None) -> str:
    if cache is not None:
        f = cache / "ve19_201911_5m.csv"
        if f.exists():
            return f.read_text()
    with urllib.request.urlopen(URL, timeout=300) as r:
        text = r.read().decode()
    if cache is not None:
        cache.mkdir(parents=True, exist_ok=True)
        (cache / "ve19_201911_5m.csv").write_text(text)
    return text


def series(text: str) -> tuple[np.ndarray, np.ndarray]:
    """Minutes after EPOCH and levels in cm, the gaps left out."""
    rows = list(csv.reader(io.StringIO(text)))[2:]
    t, v = [], []
    for r in rows:
        if len(r) < 2 or r[1] in ("", "NaN"):
            continue
        when = dt.datetime.fromisoformat(r[0])
        t.append((when - EPOCH).total_seconds() / 60.0)
        v.append(float(r[1]) * 100.0)
    return np.array(t), np.array(v)


def fit(t: np.ndarray, v: np.ndarray) -> tuple[np.ndarray, float]:
    """The constituents' (cos, sin) amplitudes and the mean."""
    hours = t / 60.0
    cols = [np.ones_like(hours)]
    for s in SPEEDS.values():
        w = np.radians(s) * hours
        cols += [np.cos(w), np.sin(w)]
    a = np.stack(cols, axis=1)
    coef, *_ = np.linalg.lstsq(a, v, rcond=None)
    return coef[1:], float(coef[0])


def astro(t: np.ndarray, coef: np.ndarray, mean: float) -> np.ndarray:
    hours = t / 60.0
    out = np.full_like(hours, mean)
    for k, s in enumerate(SPEEDS.values()):
        w = np.radians(s) * hours
        out += coef[2 * k] * np.cos(w) + coef[2 * k + 1] * np.sin(w)
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--cache", type=Path)
    args = ap.parse_args()
    t, v = series(fetch(args.cache))
    coef, mean = fit(t, v)
    grid = np.arange(FROM_MIN, TO_MIN + 1, STEP, dtype=np.float64)
    sea = np.interp(grid, t, v)
    tide = astro(grid, coef, mean)
    for k, name in enumerate(SPEEDS):
        amp = float(np.hypot(coef[2 * k], coef[2 * k + 1]))
        print(f"{name}: {amp:5.1f} cm")
    print(
        f"mean {mean:.1f} cm; sea {sea.min():.0f}..{sea.max():.0f} cm; astro {tide.min():.0f}..{tide.max():.0f} cm"
    )
    OUT.parent.mkdir(parents=True, exist_ok=True)
    head = struct.pack("<IIff", 0x41435141, len(grid), float(STEP), float(FROM_MIN))
    body = sea.astype("<f4").tobytes() + tide.astype("<f4").tobytes()
    OUT.write_bytes(head + body)
    print(f"{OUT.relative_to(ROOT)}: {len(grid)} steps, {len(head) + len(body)} bytes")


if __name__ == "__main__":
    main()
