#!/usr/bin/env bash
# Weaver Ants' evidence: plays the phone alone (plans/start.json) and the room (plans/room.json: a TV and three
# phones), then makes from their films
#   alone.mp4   the phone alone, with its sound
#   room.mp4    the screen with the three pads beside it, the screen's sound with phone 1's mixed under it
#               (the check records no pad's sound: src/padsound.rs plays phone 1's part of the plan)
#   stills      half-size PNGs of the room's shots, and a pad alone with its label drawn on (shell_text.py)
# and deletes the raw frames.
#
#     bash tools/toys/weaverants/evidence.sh <scratch dir> <evidence dir> [name prefix, e.g. final-]
#
# Needs the check built (cargo build --release -p weaverants; CARGO_TARGET_DIR is read), ffmpeg, and a Vulkan
# driver (VK_ICD_FILENAMES on a machine without a GPU).
set -euo pipefail
WORK="$1"; EV="$2"; P="${3:-}"
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
TOY="$ROOT/toys/weaverants"
CHECK="${CARGO_TARGET_DIR:-$ROOT/toys/target}/release/weaverants-check"
mkdir -p "$WORK" "$EV"
cd "$TOY"
play() {
  rm -rf "${WORK:?}/$1"
  "$CHECK" play "plans/$1.json" "$WORK/$1" | grep -E "loudness|worst|FAIL" || true
}
# one plan's raw frames at a time: the room's alone are several GB
play start
bash "$ROOT/tools/toys/film.sh" "$WORK/start" plans/start.json >/dev/null
# kept small: the film tool's encode, again at a lower rate
ffmpeg -loglevel error -y -i "$WORK/start/film.mp4" -c:v libx264 -crf 30 -preset slow -pix_fmt yuv420p -c:a aac "$EV/${P}alone.mp4"
rm -rf "$WORK/start/film"
play room
R="$WORK/room"
(cd "$ROOT/toys" && PADSOUND="$WORK/pad1.wav" cargo test -q --release -p weaverants padsound -- --ignored >/dev/null)
# the screen at 1440 wide, each pad at the screen's height beside it, played at the films' 16 frames a second
ffmpeg -loglevel error -y -framerate 16 -i "$R/film/%04d.png" \
  -framerate 16 -i "$R/pad1/film/%04d.png" -framerate 16 -i "$R/pad2/film/%04d.png" \
  -framerate 16 -i "$R/pad3/film/%04d.png" -i "$R/audio.wav" -i "$WORK/pad1.wav" \
  -filter_complex "[0]scale=1440:810[s];[1]scale=-2:810[a];[2]scale=-2:810[b];[3]scale=-2:810[c];[s][a][b][c]hstack=inputs=4[v];[5:a]aresample=48000,pan=stereo|c0=c0|c1=c0[p];[4:a][p]amix=inputs=2:normalize=0:weights=1 0.7[m]" \
  -map "[v]" -map "[m]" -c:v libx264 -crf 30 -preset slow -pix_fmt yuv420p -c:a aac -shortest "$EV/${P}room.mp4"
for s in three slip woven nest iris; do
  ffmpeg -loglevel error -y -i "$R/$s.png" -vf "scale=iw/2:-2" "$EV/${P}$s.png"
done
python3 "$ROOT/tools/kit/shell_text.py" "$R/pad1" >/dev/null || true
PAD="$R/pad1/pulling.shell.png"; [ -f "$PAD" ] || PAD="$R/pad1/pulling.png"
ffmpeg -loglevel error -y -i "$PAD" -vf "scale=iw/2:-2" "$EV/${P}pad.png"
[ -f "$R/pad3/left.png" ] && ffmpeg -loglevel error -y -i "$R/pad3/left.png" -vf "scale=iw/2:-2" "$EV/${P}pad-left.png"
rm -rf "$R/film" "$R"/pad*/film
ls -l "$EV"
