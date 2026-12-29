#!/usr/bin/env bash
# The Crossing's animals posed in a row close by on the river, to judge how they are painted (a wildebeest
# side on, three-quarters, head on, grazing and walking; a zebra side on and head on): one still,
# <out>/001.00.png, the row about two thirds of the way down.
#
#     bash tools/toys/crossing/sitters.sh <out-dir>
#
# (`CROSSING_SITTERS` makes the toy paint them, `beasts::sitters`; never set on a phone.)
set -euo pipefail
OUT="${1:?out dir}"
cd "$(dirname "$0")/../../../toys"
PLAN="$(mktemp --suffix .json)"
echo '{"size": [1179, 2556], "ppp": 3, "seconds": 1.2, "fps": 24, "events": [], "shots": [1.0]}' > "$PLAN"
cargo build -q -p crossing --release --bin crossing-check
CROSSING_SITTERS=1 cargo run -q -p crossing --release --bin crossing-check -- play "$PLAN" "$OUT"
rm -f "$PLAN"
