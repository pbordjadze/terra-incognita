#!/usr/bin/env bash
# Films two of Gold Pan's plans side by side (for a critic: an untouched round beside a played one), at
# half size, with the right one's sound; the frames go in a scratch directory and are deleted once encoded.
#
#     bash tools/toys/goldpan/beside.sh <left plan> <right plan> <seconds> <out.mp4> [scratch dir]
#
# Needs the check built: cargo build --release -p goldpan --bin goldpan-check (CARGO_TARGET_DIR honoured).
set -euo pipefail
LEFT="$1"; RIGHT="$2"; SECS="$3"; OUT="$4"; TMP="${5:-/tmp/goldpan/beside}"
CHECK="${CARGO_TARGET_DIR:-toys/target}/release/goldpan-check"
mkdir -p "$TMP"
for side in left right; do
  plan="$LEFT"; [ "$side" = right ] && plan="$RIGHT"
  python3 - "$plan" "$SECS" "$TMP/$side.json" <<'PY'
import json, sys
p = json.load(open(sys.argv[1]))
s = float(sys.argv[2])
p['seconds'] = s
p['film'] = {'from': 0.0, 'to': s, 'every': 1 / 30}
p['shots'] = []
p['audio'] = True
json.dump(p, open(sys.argv[3], 'w'))
PY
  rm -rf "${TMP:?}/$side"
  "$CHECK" play "$TMP/$side.json" "$TMP/$side" --size 590x1278 --ppp 1.5 | tail -1
done
ffmpeg -loglevel error -y -framerate 30 -i "$TMP/left/film/%04d.png" -framerate 30 -i "$TMP/right/film/%04d.png" \
  -i "$TMP/right/audio.wav" -filter_complex "[0:v][1:v]hstack=2[v]" -map "[v]" -map 2:a -c:a aac -shortest \
  -c:v libx264 -pix_fmt yuv420p -crf 26 "$OUT"
rm -rf "${TMP:?}/left/film" "${TMP:?}/right/film"
ls -l "$OUT"
