#!/usr/bin/env bash
# Plays one of Beavers' plans small and fast (a third of its size, no film, no sound) and lays its shots
# side by side in one picture, for looking at a change between full renders.
#
#     bash tools/toys/beavers/peek.sh <plan-name> [out-dir=/tmp/beavers-peek]   # <out>/<plan>.png
set -euo pipefail
name=$1
out=${2:-/tmp/beavers-peek}
here=$(cd "$(dirname "$0")/../../.." && pwd)
target=${CARGO_TARGET_DIR:-$here/toys/target}
mkdir -p "$out"
python3 - "$here/toys/beavers/plans/$name.json" "$out/$name.json" <<'PY'
import json, sys
p = json.load(open(sys.argv[1]))
p["size"] = [393, 852]
p["ppp"] = 1
p.pop("film", None)
p["audio"] = False
json.dump(p, open(sys.argv[2], "w"))
PY
(cd "$here/toys" && CARGO_TARGET_DIR=$target cargo build --release -q -p beavers --bin beavers-check)
rm -rf "${out:?}/$name"
"$target/release/beavers-check" play "$out/$name.json" "$out/$name" | tail -1
python3 - "$out/$name" "$out/$name.png" <<'PY'
import glob, sys
from PIL import Image
shots = sorted(glob.glob(sys.argv[1] + "/*.png"))
ims = [Image.open(s) for s in shots]
w, h = ims[0].size
sheet = Image.new("RGB", (w * len(ims), h))
for i, im in enumerate(ims):
    sheet.paste(im.convert("RGB"), (i * w, 0))
sheet.save(sys.argv[2])
print(sys.argv[2], len(ims), "shots")
PY
