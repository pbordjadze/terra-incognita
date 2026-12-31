#!/usr/bin/env bash
# The Line's evidence for a critic: a plan's film played in ten-second pieces (each piece's frames encoded
# and deleted before the next, so the disk never holds more than one piece), the pieces joined, the plan's
# sound laid under; a plan with a friend gives both phones side by side (this phone left, the friend's
# right). Four stills are copied as they are from the plan's named shots.
#
#     bash tools/toys/chappe/evidence.sh <check-binary> <plan.json> <out.mp4> [piece-seconds=10]
set -euo pipefail
bin=$1; plan=$(realpath "$2"); out=$(realpath -m "$3"); piece=${4:-10}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
read -r from to every seconds friend < <(python3 -c '
import json, sys
p = json.load(open(sys.argv[1]))
f = p["film"]
print(f.get("from", 0), f["to"], f["every"], p["seconds"], int("friend" in p))' "$plan")
fps=$(python3 -c "print(round(1 / $every, 3))")
n=0
start=$from
while python3 -c "import sys; sys.exit(0 if $start < $to - 1e-6 else 1)"; do
  end=$(python3 -c "print(min($start + $piece, $to))")
  python3 - "$plan" "$work/p.json" "$start" "$end" <<'PY'
import json, sys
p = json.load(open(sys.argv[1]))
a, b = float(sys.argv[3]), float(sys.argv[4])
p["film"]["from"], p["film"]["to"] = a, b
p["shots"] = []
if "friend" in p:
    p["friend"]["film"]["from"], p["friend"]["film"]["to"] = a, b
    p["friend"]["shots"] = []
json.dump(p, open(sys.argv[2], "w"))
PY
  rm -rf "$work/run"
  "$bin" play "$work/p.json" "$work/run" >/dev/null
  for side in . friend; do
    [ -d "$work/run/$side/film" ] || continue
    tag=$([ "$side" = . ] && echo a || echo b)
    ffmpeg -loglevel error -y -framerate "$fps" -i "$work/run/$side/film/%04d.png" \
      -c:v libx264 -crf 20 -pix_fmt yuv420p "$work/$tag-$(printf %03d $n).mp4"
  done
  cp "$work/run/audio.wav" "$work/audio.wav" 2>/dev/null || true
  rm -rf "$work/run"
  n=$((n + 1))
  start=$end
done
for tag in a b; do
  ls "$work/$tag"-*.mp4 >/dev/null 2>&1 || continue
  for f in "$work/$tag"-*.mp4; do echo "file '$f'"; done > "$work/$tag.txt"
  ffmpeg -loglevel error -y -f concat -safe 0 -i "$work/$tag.txt" -c copy "$work/$tag.mp4"
done
if [ "$friend" = 1 ]; then
  ffmpeg -loglevel error -y -i "$work/a.mp4" -i "$work/b.mp4" -ss "$from" -i "$work/audio.wav" \
    -filter_complex "[0:v][1:v]hstack=inputs=2[v]" -map "[v]" -map 2:a -c:v libx264 -crf 22 \
    -pix_fmt yuv420p -c:a aac -shortest "$out"
else
  ffmpeg -loglevel error -y -i "$work/a.mp4" -ss "$from" -i "$work/audio.wav" -map 0:v -map 1:a \
    -c:v copy -c:a aac -shortest "$out"
fi
ls -l "$out"
echo "($seconds s plan, film $from to $to s at $fps fps)"
