#!/usr/bin/env bash
# Abu Simbel's critic evidence: plays the named plans (all of them when none is named) with the check binary
# from $CARGO_TARGET_DIR (default toys/target), films each that has a film, and makes its contact sheet.
# tools/toys/evidence.sh does the same for the default target directory; this one serves a shared one.
#
#     CARGO_TARGET_DIR=/path bash tools/toys/abusimbel/evidence.sh <out-dir> [plan ...]
set -euo pipefail
out=$(realpath -m "$1")
shift
here=$(cd "$(dirname "$0")/../../.." && pwd)
target=${CARGO_TARGET_DIR:-$here/toys/target}
cd "$here/toys"
cargo build --release -q -p abusimbel --bin abusimbel-check
plans=("$@")
[ ${#plans[@]} -gt 0 ] || plans=(start date flash switches rules info)
mkdir -p "$out/plans"
for name in "${plans[@]}"; do
  plan=abusimbel/plans/$name.json
  rm -rf "${out:?}/${name:?}"
  cp "$plan" "$out/plans/"
  "$target/release/abusimbel-check" play "$plan" "$out/$name" | grep -E "loudness|worst" || true
  if [ -d "$out/$name/film" ]; then
    bash "$here/tools/toys/film.sh" "$out/$name" "$plan" >/dev/null
    rm -rf "${out:?}/${name:?}/film"
  fi
done
