#!/usr/bin/env bash
# Two phones side by side: a played together plan's film (this phone, <out>/film) and its friend's
# (<out>/friend/film) as one MP4, each half size, with this phone's sound (and the friend's beside it, if the
# check wrote one), so a critic sees and hears both phones at once.
#
#     cd toys && cargo run --release -p tides --bin tides-check -- play tides/plans/together.json <out>
#     bash tools/toys/tides/pair.sh <out> <out.mp4> [fps=24]
# (with tools/toys/tides/shrink_film.py run beside the check, the frames are half-size JPEGs: they are taken as they are)
set -euo pipefail
OUT="$1"; MP4="$2"; FPS="${3:-24}"
# frames as the check wrote them, or as shrink_film.py left them (half size already: then no halving here)
EXT=png; HALF=iw/2
if [ -f "$OUT/film/0001.jpg" ] || [ -f "$OUT/film/0000.jpg" ]; then EXT=jpg; HALF=iw; fi
[ -d "$OUT/film" ] && [ -d "$OUT/friend/film" ] || { echo "no $OUT/film and $OUT/friend/film"; exit 1; }
AUDIO=()
MAP=()
if [ -f "$OUT/friend/audio.wav" ] && [ -f "$OUT/audio.wav" ]; then
  AUDIO=(-i "$OUT/audio.wav" -i "$OUT/friend/audio.wav")
  MAP=(-filter_complex "[0:v]scale=$HALF:-2[a];[1:v]scale=$HALF:-2[b];[a][b]hstack=2[v];[2:a]pan=stereo|c0=c0|c1=c1[l];[3:a]pan=stereo|c0=c0|c1=c1[r];[l][r]amix=inputs=2:normalize=0[s]" -map "[v]" -map "[s]" -c:a aac -shortest)
elif [ -f "$OUT/audio.wav" ]; then
  AUDIO=(-i "$OUT/audio.wav")
  MAP=(-filter_complex "[0:v]scale=$HALF:-2[a];[1:v]scale=$HALF:-2[b];[a][b]hstack=2[v]" -map "[v]" -map 2:a -c:a aac -shortest)
else
  MAP=(-filter_complex "[0:v]scale=$HALF:-2[a];[1:v]scale=$HALF:-2[b];[a][b]hstack=2[v]" -map "[v]")
fi
ffmpeg -loglevel error -y -framerate "$FPS" -i "$OUT/film/%04d.$EXT" -framerate "$FPS" -i "$OUT/friend/film/%04d.$EXT" \
  "${AUDIO[@]}" "${MAP[@]}" -c:v libx264 -pix_fmt yuv420p -crf 26 -movflags +faststart "$MP4"
echo "$MP4"
