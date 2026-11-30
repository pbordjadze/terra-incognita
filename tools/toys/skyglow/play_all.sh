#!/usr/bin/env bash
# Plays every Skyglow plan headless and makes each filmed one watchable (an MP4 and a contact sheet), for a
# critic or a session to look at without a device: toys/build/out/skyglow/<plan>/.
#
#     bash tools/toys/skyglow/play_all.sh [plan ...]     # every plan when none is named
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT/toys"
plans=("$@")
[ ${#plans[@]} -gt 0 ] || plans=(start dark hands switches info rules chaos)
for p in "${plans[@]}"; do
  out="build/out/skyglow/$p"
  rm -rf "$out"
  cargo run --release -q -p skyglow --bin skyglow-check -- play "skyglow/plans/$p.json" "$out" 2>&1 \
    | grep -E "loudness|worst frame|error|panicked|WARN|EXPECT|taps" | sed "s/^/$p: /"
  if [ -d "$out/film" ]; then bash "$ROOT/tools/toys/film.sh" "$out" "skyglow/plans/$p.json" > /dev/null; fi
done
