#!/usr/bin/env bash
# Weaver Ants' evidence: plays the phone alone (plans/start.json) and the room (plans/room.json: a TV and three
# phones), then makes from their films
#   alone.mp4   the phone alone, with its sound
#   room.mp4    the screen with the three pads beside it, the screen's sound
#   stills      half-size PNGs of the room's shots, and a pad alone with its label drawn on (shell_text.py)
# and deletes the raw frames.
#
#     bash tools/toys/weaverants/evidence.sh <scratch dir> <evidence dir>
#
# Needs the check built (cargo build --release -p weaverants; CARGO_TARGET_DIR is read), ffmpeg, and a Vulkan
# driver (VK_ICD_FILENAMES on a machine without a GPU).
set -euo pipefail
WORK="$1"; EV="$2"
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
TOY="$ROOT/toys/weaverants"
CHECK="${CARGO_TARGET_DIR:-$ROOT/toys/target}/release/weaverants-check"
mkdir -p "$WORK" "$EV"
cd "$TOY"
for p in start room; do
  rm -rf "${WORK:?}/$p"
  "$CHECK" play "plans/$p.json" "$WORK/$p" | grep -E "loudness|worst|FAIL" || true
done
bash "$ROOT/tools/toys/film.sh" "$WORK/start" plans/start.json >/dev/null
cp "$WORK/start/film.mp4" "$EV/alone.mp4"
R="$WORK/room"
# the screen at 1440 wide, each pad at the screen's height beside it, played at the films' 16 frames a second
ffmpeg -loglevel error -y -framerate 16 -i "$R/film/%04d.png" \
  -framerate 16 -i "$R/pad1/film/%04d.png" -framerate 16 -i "$R/pad2/film/%04d.png" \
  -framerate 16 -i "$R/pad3/film/%04d.png" -i "$R/audio.wav" \
  -filter_complex "[0]scale=1440:810[s];[1]scale=-2:810[a];[2]scale=-2:810[b];[3]scale=-2:810[c];[s][a][b][c]hstack=inputs=4[v]" \
  -map "[v]" -map 4:a -c:v libx264 -pix_fmt yuv420p -c:a aac -shortest "$EV/room.mp4"
for s in alone three slip after; do
  ffmpeg -loglevel error -y -i "$R/$s.png" -vf "scale=iw/2:-2" "$EV/$s.png"
done
python3 "$ROOT/tools/kit/shell_text.py" "$R/pad1" >/dev/null || true
PAD="$R/pad1/pulling.shell.png"; [ -f "$PAD" ] || PAD="$R/pad1/pulling.png"
ffmpeg -loglevel error -y -i "$PAD" -vf "scale=iw/2:-2" "$EV/pad.png"
rm -rf "$WORK/start/film" "$R/film" "$R"/pad*/film
ls -l "$EV"
