#!/usr/bin/env bash
# Pteroptyx's gates in one run, logged as it goes: the monkey (chaos, seeds 1-3, 30 s), then every plan
# played (with the touch check), each film made into an MP4 (the friend's beside it for a together plan)
# and its frames deleted at once, so a full run needs little disk. `plays` skips the monkey; PLANS picks.
#
#     CARGO_TARGET_DIR=<yours> cargo build --release -p pteroptyx --bin pteroptyx-check
#     bash tools/toys/pteroptyx/gates.sh <out-dir> [plays]
set -euo pipefail
here=$(cd "$(dirname "$0")/../../.." && pwd)
out=$(realpath -m "$1")
B=${CARGO_TARGET_DIR:-$here/toys/target}/release/pteroptyx-check
cd "$here/toys"
mkdir -p "$out"
if [ "${2:-}" != plays ]; then
  echo "== chaos"; nice "$B" chaos --seeds 1,2,3 --seconds 30 2>&1 | tail -4
fi
for p in ${PLANS:-pteroptyx/plans/*.json}; do
  n=$(basename "$p" .json); echo "== play $n"; rm -rf "${out:?}/$n"
  nice "$B" play "$p" "$out/$n" 2>&1 | grep -E "WARN|FAIL|worst frame" || true
  if [ -d "$out/$n/film" ]; then bash "$here/tools/toys/film.sh" "$out/$n" "$p" >/dev/null 2>&1; fi
  if [ -d "$out/$n/friend/film" ]; then
    ffmpeg -loglevel error -y -framerate 24 -i "$out/$n/friend/film/%04d.png" \
      -vf "scale='min(1080,iw)':-2" -c:v libx264 -pix_fmt yuv420p "$out/$n/friend.mp4"
    rm -rf "$out/$n/friend/film"
  fi
  rm -rf "$out/$n/film"
done
