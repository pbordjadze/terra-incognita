#!/usr/bin/env bash
# The reindeer toy's critic evidence: a whole go led by a finger (filmed with its sound, ending in a win), a
# go lost to the tide (stills), and the pitch frame at full phone size. Run from the repository's root:
#
#     bash tools/toys/reindeer/evidence.sh <out-dir>     # needs CARGO_TARGET_DIR's reindeer-check built
#
# Writes <out>/start.mp4, pitch.png, still-*.png.
set -euo pipefail
out=$(realpath -m "$1")
here=$(cd "$(dirname "$0")/../../.." && pwd)
bin="${CARGO_TARGET_DIR:-$here/toys/target}/release/reindeer-check"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$out"
"$bin" play "$here/tools/toys/reindeer/go.json" "$work/go" | tail -1
"$bin" play "$here/tools/toys/reindeer/lost.json" "$work/lost" | tail -1
bash "$here/tools/toys/film.sh" "$work/go" "$here/tools/toys/reindeer/go.json" >/dev/null
ffmpeg -loglevel error -y -i "$work/go/film.mp4" -vf scale=540:-2 -c:v libx264 -crf 30 -preset slow \
  -pix_fmt yuv420p -c:a aac -b:a 96k "$out/start.mp4"
cp "$work/go/022.00.png" "$out/still-into-the-tide.png"
cp "$work/go/069.50.png" "$out/still-won-the-flourish.png"
cp "$work/lost/062.00.png" "$out/still-carried-past.png"
cp "$work/lost/079.00.png" "$out/still-lost-to-the-tide.png"
python3 - "$here/tools/toys/reindeer/go.json" "$work/pitch.json" <<'PY'
import json, sys
p = json.load(open(sys.argv[1]))
p.update(size=[1179, 2556], ppp=3, seconds=22.5, shots=[22.0], audio=False)
p.pop("film")
json.dump(p, open(sys.argv[2], "w"))
PY
"$bin" play "$work/pitch.json" "$work/pitch" | tail -1
cp "$work/pitch/022.00.png" "$out/pitch.png"
ls -l "$out"
