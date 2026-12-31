#!/usr/bin/env bash
# The shared roost as it looks with strangers in it, before the kit's world line is on this branch: the toy
# played by its crowd harness (toys/cranes/src/bin/crowd.rs: forty simulated people, world::Crowd), filmed
# with its sound, beside the same plan played alone.
#   bash tools/toys/cranes/crowd.sh [out-dir]        (CRANES_CROWD=<n> for another crowd, at most 64)
# Writes <out>/crowd/ and <out>/alone/ (shots, film, audio.wav) and <out>/together.mp4 (the two side by side).
set -euo pipefail
root="$(cd "$(dirname "$0")/../../.." && pwd)"
out="${1:-$root/toys/build/cranes/crowd}"
plan="$root/tools/toys/cranes/crowd.json"
cd "$root/toys"
cargo build --release -p cranes --bin cranes-crowd --bin cranes-check
bin="${CARGO_TARGET_DIR:-$root/toys/target}/release"
"$bin/cranes-crowd" play "$plan" "$out/crowd"
"$bin/cranes-check" play "$plan" "$out/alone"
for side in crowd alone; do
  ffmpeg -loglevel error -y -framerate 24 -i "$out/$side/film/%04d.png" -i "$out/$side/audio.wav" \
    -vf scale=590:-2 -c:v libx264 -pix_fmt yuv420p -c:a aac -shortest "$out/$side.mp4"
done
ffmpeg -loglevel error -y -i "$out/crowd.mp4" -i "$out/alone.mp4" \
  -filter_complex "[0:v][1:v]hstack=2[v]" -map "[v]" -map 0:a -c:v libx264 -pix_fmt yuv420p -c:a aac "$out/together.mp4"
echo "$out/together.mp4 (left: forty strangers in the roost; right: alone)"
