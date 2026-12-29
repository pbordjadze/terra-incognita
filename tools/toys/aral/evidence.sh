#!/usr/bin/env bash
# Plays every plan of the Aral Sea and films each, as tools/toys/evidence.sh does, but with the binary from
# CARGO_TARGET_DIR (a shared target dir, as when several toys build at once) and the assets from TOY_ASSETS.
#
#     CARGO_TARGET_DIR=<dir> bash tools/toys/aral/evidence.sh <out-dir> [plan-name...]
set -euo pipefail
out=$(realpath -m "$1"); shift
here=$(cd "$(dirname "$0")/../../.." && pwd)
target=${CARGO_TARGET_DIR:-$here/toys/target}
export TOY_ASSETS=${TOY_ASSETS:-$here/toys/build/aral/assets}
python3 "$here/tools/toys/assets.py" aral --link >/dev/null
mkdir -p "$out/plans"
cd "$here/toys"
plans=("$@")
if [ ${#plans[@]} -eq 0 ]; then
  for p in aral/plans/*.json; do plans+=("$(basename "$p" .json)"); done
fi
for name in "${plans[@]}"; do
  plan=aral/plans/$name.json
  rm -rf "${out:?}/${name:?}"
  cp "$plan" "$out/plans/"
  "$target/release/aral-check" play "$plan" "$out/$name" | tail -1
  if [ -d "$out/$name/film" ]; then
    bash "$here/tools/toys/film.sh" "$out/$name" "$plan" >/dev/null
  fi
done
