#!/usr/bin/env bash
# Hail's quick look: plays a plan's shots only (no film, no sound, so it takes seconds) and lays them side
# by side at two fifths size, for the maker to look at between builds.
#
#     bash tools/toys/hail/look.sh <plan.json> <out.png> [t1,t2,...]
#
# Times given replace the plan's shots. Needs a release build of hail-check in $CARGO_TARGET_DIR (or
# target/) and `python3 tools/toys/assets.py hail --link` once.
set -euo pipefail
PLAN=$1
OUT=$2
TIMES=${3:-}
BIN=${CARGO_TARGET_DIR:-target}/release/hail-check
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
python3 - "$PLAN" "$WORK/plan.json" "$TIMES" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
d.pop("film", None)
d["audio"] = False
if sys.argv[3]:
    d["shots"] = [{"t": float(t), "name": f"s{i:02d}"} for i, t in enumerate(sys.argv[3].split(","))]
json.dump(d, open(sys.argv[2], "w"))
PY
"$BIN" play "$WORK/plan.json" "$WORK/out" | grep -E "worst|shot" | tail -1
python3 - "$WORK/out" "$OUT" <<'PY'
import glob, sys
from PIL import Image
files = sorted(glob.glob(sys.argv[1] + "/*.png"))
ims = [Image.open(f) for f in files]
w, h = ims[0].size
sheet = Image.new("RGB", (w * len(ims), h))
for i, im in enumerate(ims):
    sheet.paste(im, (i * w, 0))
sheet.resize((w * len(ims) * 2 // 5, h * 2 // 5)).save(sys.argv[2])
PY
