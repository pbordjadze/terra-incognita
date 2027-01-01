#!/usr/bin/env bash
# Barn Raising's evidence for a critic: its plans played at half a phone's size, filmed with their sound,
# each film encoded and its frames deleted before the next (disk), the two phones of a plan with a friend
# side by side (the sound is the left phone's, which hears the friend's crew in its own voice), and a few
# stills.
#
#     bash tools/toys/barnraising/evidence.sh <out-dir> [prefix]   # <prefix>alone.mp4, together.mp4, leaving.mp4, still-*.png
#
# The stills: alone at 9 s (a lift) and 49 s (the picture); together at 26 s and 40 s (the rafters going up),
# both phones side by side.
#
# Uses $CARGO_TARGET_DIR (or toys/target) for the check binary; build it first:
#     cd toys && cargo build --release -p barnraising --bin barnraising-check
set -euo pipefail
out=$(realpath -m "$1")
pre="${2:-}"
here=$(cd "$(dirname "$0")/../../.." && pwd)
bin="${CARGO_TARGET_DIR:-$here/toys/target}/release/barnraising-check"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$out"
cd "$here/toys"

film() { # <frames dir> <wav> <from> <fps> <out.mp4>
  ffmpeg -loglevel error -y -framerate "$4" -i "$1/%04d.png" -ss "$3" -i "$2" -c:a aac -shortest \
    -c:v libx264 -pix_fmt yuv420p -crf 26 "$5"
}

play() { # <plan name>
  rm -rf "${work:?}/$1"
  "$bin" play "barnraising/plans/$1.json" "$work/$1" --size 590x1278 --ppp 1.5 | tail -1
}

play start
film "$work/start/film" "$work/start/audio.wav" 0 24 "$out/${pre}alone.mp4"
for t in 9 49; do
  ffmpeg -loglevel error -y -i "$work/start/film/$(printf %04d $((t * 24 + 1))).png" "$out/${pre}still-alone-$t.png"
done
rm -rf "${work:?}/start"

for name in together leaving; do
  play "$name"
  ffmpeg -loglevel error -y -framerate 24 -i "$work/$name/film/%04d.png" -framerate 24 -i "$work/$name/friend/film/%04d.png" \
    -i "$work/$name/audio.wav" \
    -filter_complex "[0:v][1:v]hstack=inputs=2[v]" \
    -map "[v]" -map 2:a -c:v libx264 -pix_fmt yuv420p -crf 26 -c:a aac -shortest "$out/$pre$name.mp4"
  if [ "$name" = together ]; then
    for t in 26 40; do
      ffmpeg -loglevel error -y -ss "$t" -i "$out/$pre$name.mp4" -frames:v 1 "$out/${pre}still-together-$t.png"
    done
  fi
  rm -rf "${work:?}/$name"
done
ls -l "$out"
