#!/usr/bin/env bash
# St Helena's evidence for a critic round, with the cargo target shared by several worktrees (the kit's
# tools/toys/evidence.sh assumes toys/target): every plan played and filmed, its raw frames deleted once the
# film is made (they fill the disk).
#
#     CARGO_TARGET_DIR=<dir> bash tools/toys/sthelena/evidence.sh <out-dir> [plan ...]
set -euo pipefail
out=$(realpath -m "$1"); shift
here=$(cd "$(dirname "$0")/../../.." && pwd)
bin="${CARGO_TARGET_DIR:-$here/toys/target}/release/sthelena-check"
mkdir -p "$out/plans"
cd "$here/toys"
plans=("$@")
[ ${#plans[@]} -gt 0 ] || plans=(sthelena/plans/*.json)
for plan in "${plans[@]}"; do
  name=$(basename "$plan" .json)
  rm -rf "${out:?}/${name:?}"
  cp "$plan" "$out/plans/"
  "$bin" play "$plan" "$out/$name" | tail -3
  if [ -d "$out/$name/film" ]; then
    bash "$here/tools/toys/film.sh" "$out/$name" "$plan" >/dev/null
    rm -rf "${out:?}/${name:?}/film"
  fi
done
