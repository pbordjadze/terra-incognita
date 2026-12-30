#!/usr/bin/env bash
# Howl's evidence for a critic, from plans already played:
#   check=<howl-check> bash tools/toys/howl/evidence.sh <played-dir> <out-dir>
# where <played-dir> holds `start/` and `room/` (`howl-check play-all toys/howl/plans <played-dir>`).
# Writes alone.mp4 (the start plan, with its sound), room.mp4 (the screen with its three pads beside it;
# the screen's sound with each pad's own howl mixed under it, rendered by `howl-pad-sound`, panned left,
# middle and right as phones round a sofa), and half-size stills.
set -euo pipefail
played=$1
out=$2
pad_sound=${pad_sound:-$(dirname "${check:?set check to the howl-check binary}")/howl-pad-sound}
here=$(cd "$(dirname "$0")/../../.." && pwd)
mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
"$pad_sound" "$here/toys/howl/plans/room.json" "$tmp"
ffmpeg -loglevel error -y -i "$played/room/audio.wav" -i "$tmp/pad1.wav" -i "$tmp/pad2.wav" -i "$tmp/pad3.wav" \
  -filter_complex "[1]volume=0.7,pan=stereo|c0=0.9*c0|c1=0.5*c1[a];[2]volume=0.7[b];[3]volume=0.7,pan=stereo|c0=0.5*c0|c1=0.9*c1[c];[0][a][b][c]amix=inputs=4:normalize=0[m]" \
  -map "[m]" "$tmp/mix.wav"
ffmpeg -loglevel error -y -framerate 12 -i "$played/room/film/%04d.png" \
  -framerate 12 -i "$played/room/pad1/film/%04d.png" -framerate 12 -i "$played/room/pad2/film/%04d.png" \
  -framerate 12 -i "$played/room/pad3/film/%04d.png" -i "$tmp/mix.wav" \
  -filter_complex "[0]scale=1280:720[s];[1]scale=-2:720[a];[2]scale=-2:720[b];[3]scale=-2:720[c];[s][a][b][c]hstack=4[v]" \
  -map "[v]" -map 4:a -c:v libx264 -pix_fmt yuv420p -crf 26 -c:a aac -b:a 128k -shortest "$out/room.mp4"
ffmpeg -loglevel error -y -framerate 24 -i "$played/start/film/%04d.png" -i "$played/start/audio.wav" \
  -vf scale=-2:1280 -c:v libx264 -pix_fmt yuv420p -crf 26 -c:a aac -b:a 128k -shortest "$out/alone.mp4"
half() { ffmpeg -loglevel error -y -i "$1" -vf "scale=iw/2:-2" "$2"; }
half "$played/room/chorus.png" "$out/screen-chorus.png"
half "$played/room/answer.png" "$out/screen-pack-answers.png"
half "$played/room/two.png" "$out/screen-two-wolves.png"
half "$played/start/006.50.png" "$out/alone-howling.png"
half "$played/room/pad2/near.png" "$out/pad-on-your-note.png"
ffmpeg -hide_banner -i "$out/room.mp4" -af ebur128 -f null - 2>&1 | grep -E "^\s+I:" | sed 's/^/room.mp4 /'
