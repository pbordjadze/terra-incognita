#!/usr/bin/env bash
# Swarm's evidence on a small disk: a plan's shots at full size (no film), then its film rendered in parts
# at half the pixels, each part encoded and its frames deleted before the next, joined with the plan's sound.
#
#     bash tools/toys/swarm/evidence.sh <plan.json> <out-dir> [parts=3]
#
# Needs the check built (`cargo build -p swarm --release --bin swarm-check` from toys/) and ffmpeg. Writes
# <out>/shots/*.png and <out>/film.mp4.
set -euo pipefail
PLAN="$1"; OUT="$2"; PARTS="${3:-3}"
BIN="${CARGO_TARGET_DIR:-toys/target}/release/swarm-check"
mkdir -p "$OUT"
TMP="$OUT/tmp"; rm -rf "$TMP"; mkdir -p "$TMP"
# the shots, full size, and the plan's sound
python3 - "$PLAN" "$TMP/shots.json" <<'PY'
import json, sys
p = json.load(open(sys.argv[1]))
p.pop("film", None)
json.dump(p, open(sys.argv[2], "w"))
PY
"$BIN" play "$TMP/shots.json" "$OUT/shots" | tail -2
read -r FROM TO EVERY W H PPP < <(python3 -c '
import json, sys
p = json.load(open(sys.argv[1])); f = p["film"]
print(f.get("from", 0), f["to"], f["every"], p["size"][0], p["size"][1], p["ppp"])' "$PLAN")
FPS=$(python3 -c "print(round(1 / $EVERY, 3))")
HALF_PPP=$(python3 -c "print($PPP / 2)")
: > "$TMP/list.txt"
for k in $(seq 0 $((PARTS - 1))); do
  python3 - "$PLAN" "$TMP/part.json" "$k" "$PARTS" <<'PY'
import json, sys
p = json.load(open(sys.argv[1])); k, n = int(sys.argv[3]), int(sys.argv[4])
f = p["film"]; a, b = f.get("from", 0.0), f["to"]
f["from"] = a + (b - a) * k / n
f["to"] = a + (b - a) * (k + 1) / n - 1e-6
p["shots"] = []; p["audio"] = False
json.dump(p, open(sys.argv[2], "w"))
PY
  rm -rf "$TMP/part"
  "$BIN" play "$TMP/part.json" "$TMP/part" --size "$((W / 2))x$((H / 2))" --ppp "$HALF_PPP" | tail -1
  ffmpeg -loglevel error -y -framerate "$FPS" -i "$TMP/part/film/%04d.png" -vf "scale=trunc(iw/2)*2:trunc(ih/2)*2" -c:v libx264 -pix_fmt yuv420p "$TMP/p$k.mp4"
  rm -rf "$TMP/part"
  echo "file 'p$k.mp4'" >> "$TMP/list.txt"
done
AUDIO=()
[ -f "$OUT/shots/audio.wav" ] && AUDIO=(-ss "$FROM" -t "$(python3 -c "print($TO - $FROM)")" -i "$OUT/shots/audio.wav" -c:a aac -shortest)
ffmpeg -loglevel error -y -f concat -safe 0 -i "$TMP/list.txt" "${AUDIO[@]}" -c:v copy "$OUT/film.mp4"
rm -rf "$TMP"
ls -l "$OUT/film.mp4"
