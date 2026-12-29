#!/usr/bin/env bash
# The Chorus with a crowd: the toy filmed as it looks and sounds with strangers on the shared Earth, until the
# kit's world line lands and two phones can be filmed instead. Plays toys/chorus/plans/crowd.json with
# chorus-crowd (CHORUS_CROWD strangers, default 40: toys/chorus/src/crowd.rs), then makes a clip of it.
#
#   bash tools/toys/chorus/crowd.sh <out-dir> [strangers]
#
# Writes <out-dir>/play/ (the plan's shots, film and audio.wav) and <out-dir>/crowd.mp4 (1080x1920 with sound).
set -euo pipefail
out=${1:?usage: crowd.sh <out-dir> [strangers]}
n=${2:-40}
root=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$root/toys"
python3 "$root/tools/toys/assets.py" chorus --link > /dev/null
cargo build -p chorus --release --bin chorus-crowd
bin=${CARGO_TARGET_DIR:-$root/toys/target}/release/chorus-crowd
export TOY_ASSETS="$root/toys/build/chorus/assets"
CHORUS_CROWD=$n "$bin" play chorus/plans/crowd.json "$out/play"
CHORUS_CROWD=$n "$bin" clip chorus/plans/crowd.json "$out/crowd.mp4"
