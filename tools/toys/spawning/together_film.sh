#!/usr/bin/env bash
# The two phones of a played together-plan side by side, for a critic who should see both: the plan's film
# (`<out>/film`) on the left and the friend's (`<out>/friend/film`) on the right, with the first phone's
# sound, at the film's own rate (a frame every `film.every` seconds of the plan).
#
#     bash tools/toys/spawning/together_film.sh <out-dir> <plan.json> <out.mp4> [height=1280]
set -euo pipefail
OUT="$1"; PLAN="$2"; MP4="$3"; H="${4:-1280}"
[ -d "$OUT/film" ] && [ -d "$OUT/friend/film" ] || { echo "no $OUT/film and $OUT/friend/film (play the plan first)"; exit 1; }
FPS=$(python3 -c 'import json, sys; print(f"{1 / json.load(open(sys.argv[1]))["film"]["every"]:g}")' "$PLAN")
FROM=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["film"].get("from", 0))' "$PLAN")
AUDIO=()
[ -f "$OUT/audio.wav" ] && AUDIO=(-ss "$FROM" -i "$OUT/audio.wav" -map 2:a -c:a aac -shortest)
ffmpeg -loglevel error -y -framerate "$FPS" -i "$OUT/film/%04d.png" -framerate "$FPS" -i "$OUT/friend/film/%04d.png" "${AUDIO[@]}" \
  -filter_complex "[0:v]scale=-2:${H}[a];[1:v]scale=-2:${H}[b];[a]pad=iw+16:ih:0:0:black[a2];[a2][b]hstack=inputs=2,format=yuv420p[v]" \
  -map "[v]" -c:v libx264 -crf 23 "$MP4"
ls -l "$MP4"
