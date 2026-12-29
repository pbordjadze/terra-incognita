#!/usr/bin/env bash
# Floatees seen with a crowd: plays toys/floatees/crowd/*.json (or the plans given) with floatees-crowd, the
# toy as keeper of a sea shared with simulated strangers (toys/floatees/src/crowd.rs), so a critic can see and
# hear many people's toys before the world line lands. Shots, a film and the sound land in <out>/<plan>/.
#
#   bash tools/toys/floatees/crowd.sh [out-dir] [plan.json ...]     (FLOATEES_CROWD=<n> strangers, default 40)
#
# Builds with CARGO_TARGET_DIR if set; run tools/toys/assets.py floatees --link first.
set -euo pipefail
root="$(cd "$(dirname "$0")/../../.." && pwd)"
out="${1:-$root/toys/build/floatees/crowd}"
shift || true
plans=("$@")
if [ ${#plans[@]} -eq 0 ]; then
  plans=("$root"/toys/floatees/crowd/*.json)
fi
cd "$root/toys"
cargo build --release -p floatees --bin floatees-crowd
bin="${CARGO_TARGET_DIR:-$root/toys/target}/release/floatees-crowd"
export TOY_ASSETS="${TOY_ASSETS:-$root/toys/build/floatees/assets}"
for p in "${plans[@]}"; do
  name="$(basename "$p" .json)"
  "$bin" play "$p" "$out/$name"
done
