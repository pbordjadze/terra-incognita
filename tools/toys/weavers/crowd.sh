#!/usr/bin/env bash
# Weavers with the world: the toy played among forty strangers on an in-process hub (the keeper and the
# others are toys/weavers/src/crowd.rs, each its own World on the same messages the toy sends), filmed
# with its sound, so the crowd can be seen and heard before the toy has a live line.
#
#     bash tools/toys/weavers/crowd.sh <out-dir>     # <out>/film.mp4, <out>/sheet.png, the shots, the log
set -euo pipefail
out=$(realpath -m "$1")
here=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$here/toys"
cargo build --release -q -p weavers --bin weavers-crowd
target=${CARGO_TARGET_DIR:-target}
"$target/release/weavers-crowd" play "$here/tools/toys/weavers/crowd.json" "$out" | tail -4
bash "$here/tools/toys/film.sh" "$out" "$here/tools/toys/weavers/crowd.json"
