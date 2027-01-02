#!/usr/bin/env bash
# The room's evidence film: the big screen's played frames beside each phone's, with its own sound and the phones' (each
# rendered by pad_sound.py, since the check records only the screen's) mixed in, the mix's peak held to
# -2.5 dBFS before the AAC encode so the film never reaches 0 dB, and its loudness and peak printed.
#
#     cargo run --release -p crickets --bin crickets-check -- play crickets/plans/room.json <out>   # in toys/
#     bash tools/toys/crickets/room_film.sh <out> <room.mp4>
set -euo pipefail
S="$1"; MP4="$2"; HERE="$(cd "$(dirname "$0")" && pwd)"; ROOT="$HERE/../../.."
PLAN="$ROOT/toys/crickets/plans/room.json"
[ -f "$S/audio.wav" ] && [ -d "$S/film" ] || { echo "no $S/audio.wav or $S/film: play room.json first"; exit 1; }
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
N=$(python3 -c 'import json,sys; print(len(json.load(open(sys.argv[1]))["pads"]))' "$PLAN")
INPUTS=(-i "$S/audio.wav"); WEIGHTS="1"
for ((k = 1; k <= N; k++)); do
  python3 "$HERE/pad_sound.py" "$PLAN" "$k" "$TMP/pad$k.wav"
  INPUTS+=(-i "$TMP/pad$k.wav"); WEIGHTS="$WEIGHTS 0.6"
done
# the phones are across the room from the screen: quieter than it, summed without amix's own scaling
ffmpeg -loglevel error -y "${INPUTS[@]}" \
  -filter_complex "amix=inputs=$((N + 1)):weights='$WEIGHTS':normalize=0:duration=first" -c:a pcm_f32le "$TMP/sum.wav"
PEAK=$(ffmpeg -hide_banner -i "$TMP/sum.wav" -af astats=measure_perchannel=none -f null - 2>&1 | sed -n 's/.*Peak level dB: \(-\?[0-9.]*\).*/\1/p' | tail -1)
GAIN=$(python3 -c "print(f'{min(0.0, -2.5 - float(\"$PEAK\")):.2f}')")
ffmpeg -loglevel error -y -i "$TMP/sum.wav" -af "volume=${GAIN}dB" -c:a pcm_f32le "$TMP/mix.wav"
# the screen and each phone side by side, all 720 high
V=(-framerate 24 -i "$S/film/%04d.png"); F="[0]scale=-2:720[v0];"; J="[v0]"
for ((k = 1; k <= N; k++)); do
  V+=(-framerate 24 -i "$S/pad$k/film/%04d.png"); F+="[$k]scale=-2:720[v$k];"; J+="[v$k]"
done
ffmpeg -loglevel error -y "${V[@]}" -i "$TMP/mix.wav" -filter_complex "${F}${J}hstack=inputs=$((N + 1))[v]" \
  -map "[v]" -map "$((N + 1)):a" -c:a aac -b:a 192k -shortest -c:v libx264 -pix_fmt yuv420p "$MP4"
echo "mix: summed peak ${PEAK} dB, gain ${GAIN} dB"
ffmpeg -hide_banner -i "$MP4" -af volumedetect -f null - 2>&1 | grep -E "mean_volume|max_volume" | sed 's/.*\] /film: /'
