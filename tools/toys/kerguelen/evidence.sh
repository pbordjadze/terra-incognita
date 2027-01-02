#!/usr/bin/env bash
# A critic round's evidence for Kerguelen, as tools/toys/evidence.sh makes it, but with a shared cargo
# target (CARGO_TARGET_DIR) and the raw frames deleted as soon as each film is made, so a round costs a few
# tens of MB of disk. Each plan's stills, film.mp4 (real time, with sound) and contact sheet land in
# <out>/<plan>/; with --shell, the sheet's text is drawn on the info and rules shots (tools/kit/shell_text.py).
#
#     bash tools/toys/kerguelen/evidence.sh <out-dir> [plan ...]
set -euo pipefail
out=$(realpath -m "$1"); shift
here=$(cd "$(dirname "$0")/../../.." && pwd)
target=${CARGO_TARGET_DIR:-$here/toys/target}
cd "$here/toys"
cargo build --release -q -p kerguelen --bin kerguelen-check
plans=("$@")
[ ${#plans[@]} -gt 0 ] || plans=(start iron stir switches info rules)
mkdir -p "$out"
for name in "${plans[@]}"; do
  plan="kerguelen/plans/$name.json"
  rm -rf "${out:?}/${name:?}"
  "$target/release/kerguelen-check" play "$plan" "$out/$name" | grep -v '^shot' | tail -2
  if [ -d "$out/$name/film" ]; then
    bash "$here/tools/toys/film.sh" "$out/$name" "$plan" >/dev/null
    rm -rf "${out:?}/${name:?}/film"
  fi
  rm -f "$out/$name/audio.wav"
done
