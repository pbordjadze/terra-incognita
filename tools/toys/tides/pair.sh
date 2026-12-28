#!/usr/bin/env bash
# Two phones side by side: a played together plan's film (this phone, <out>/film) and its friend's
# (<out>/friend/film) as one MP4, each half size, with this phone's sound (and the friend's beside it, if the
# check wrote one), so a critic sees and hears both phones at once.
#
#     cd toys && cargo run --release -p tides --bin tides-check -- play tides/plans/together.json <out>
#     bash tools/toys/tides/pair.sh <out> <out.mp4> [fps=24]
set -euo pipefail
OUT="$1"; MP4="$2"; FPS="${3:-24}"
[ -d "$OUT/film" ] && [ -d "$OUT/friend/film" ] || { echo "no $OUT/film and $OUT/friend/film"; exit 1; }
AUDIO=()
MAP=()
if [ -f "$OUT/friend/audio.wav" ] && [ -f "$OUT/audio.wav" ]; then
  AUDIO=(-i "$OUT/audio.wav" -i "$OUT/friend/audio.wav")
  MAP=(-filter_complex "[0:v]scale=iw/2:-2[a];[1:v]scale=iw/2:-2[b];[a][b]hstack=2[v];[2:a]pan=stereo|c0=c0|c1=c1[l];[3:a]pan=stereo|c0=c0|c1=c1[r];[l][r]amix=inputs=2:normalize=0[s]" -map "[v]" -map "[s]" -c:a aac -shortest)
elif [ -f "$OUT/audio.wav" ]; then
  AUDIO=(-i "$OUT/audio.wav")
  MAP=(-filter_complex "[0:v]scale=iw/2:-2[a];[1:v]scale=iw/2:-2[b];[a][b]hstack=2[v]" -map "[v]" -map 2:a -c:a aac -shortest)
else
  MAP=(-filter_complex "[0:v]scale=iw/2:-2[a];[1:v]scale=iw/2:-2[b];[a][b]hstack=2[v]" -map "[v]")
fi
ffmpeg -loglevel error -y -framerate "$FPS" -i "$OUT/film/%04d.png" -framerate "$FPS" -i "$OUT/friend/film/%04d.png" \
  "${AUDIO[@]}" "${MAP[@]}" -c:v libx264 -pix_fmt yuv420p -crf 26 -movflags +faststart "$MP4"
echo "$MP4"
