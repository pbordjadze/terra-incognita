#!/usr/bin/env bash
# The Home of the Blizzard's evidence for a critic round, kind to a shared disk: plays each of the toy's plans
# with the check (built in $CARGO_TARGET_DIR, default toys/target), makes each film with tools/toys/film.sh,
# then deletes the film's raw frames at once (a full-size film's frames run to most of a gigabyte).
#
#     CARGO_TARGET_DIR=/path bash tools/toys/denison/evidence.sh <out-dir> [plan-name ...]
set -euo pipefail
out=$(realpath -m "$1"); shift
here=$(cd "$(dirname "$0")/../../.." && pwd)
target=${CARGO_TARGET_DIR:-$here/toys/target}
mkdir -p "$out/plans"
cd "$here/toys"
cargo build --release -q -p denison --bin denison-check
plans=("$@")
if [ ${#plans[@]} -eq 0 ]; then
  for p in denison/plans/*.json; do plans+=("$(basename "$p" .json)"); done
fi
for name in "${plans[@]}"; do
  plan="denison/plans/$name.json"
  rm -rf "${out:?}/${name:?}"
  cp "$plan" "$out/plans/"
  "$target/release/denison-check" play "$plan" "$out/$name" | tail -1
  if [ -d "$out/$name/film" ]; then
    bash "$here/tools/toys/film.sh" "$out/$name" "$plan" >/dev/null
    rm -rf "${out:?}/${name:?}/film"
  fi
done
