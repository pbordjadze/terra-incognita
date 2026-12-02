#!/usr/bin/env bash
# Every toy's monkey (toy-kit check_chaos.rs), one after another, each toy's lines and its verdict, so a
# change to the kit or to many toys can be measured against every budget at once (and a toy.json ceiling
# tightened to what it now takes). Run from the repository's root, on a quiet machine (the frames are
# timed: another job running doubles them):
#
#     bash tools/toys/monkey_all.sh [seconds] [seeds] [toy ...]      # defaults: 20, 1, every toy
#     MONKEY_FLAGS=--deep bash tools/toys/monkey_all.sh 60 11,12      # with the monkey's extras
#
# Needs what the toys' CI check needs (Mesa's software Vulkan: mesa-vulkan-drivers). CI's own run is
# three seeds of 30 seconds a toy (toys.yml).
set -euo pipefail
cd "$(dirname "$0")/../../toys"
seconds=${1:-20}
seeds=${2:-1}
shift $(( $# > 2 ? 2 : $# ))
if [ $# -gt 0 ]; then toys=("$@"); else
  mapfile -t toys < <(for d in */plans; do dirname "$d"; done)
fi
read -ra flags <<< "${MONKEY_FLAGS:-}"
for t in "${toys[@]}"; do
  python3 ../tools/toys/assets.py "$t" --link > /dev/null
  cargo build -q --release -p "$t" --bin "$t-check"
  echo "== $t"
  "target/release/$t-check" chaos --seeds "$seeds" --seconds "$seconds" "${flags[@]}" 2>&1 | grep -v '^chaos: ' || true
done
