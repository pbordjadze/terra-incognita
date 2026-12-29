#!/usr/bin/env bash
# Flamingos' critic evidence: every plan played and filmed, with the check binary from $CARGO_TARGET_DIR
# (tools/toys/evidence.sh assumes toys/target; this one honours a shared target directory), then a
# contact sheet of each plan's shots at a third size (shots.png).
#
#     CARGO_TARGET_DIR=/path/to/target bash tools/toys/flamingos/evidence.sh <out-dir> [plan ...]
set -euo pipefail
out=$(realpath -m "$1")
shift
here=$(cd "$(dirname "$0")/../../.." && pwd)
target=${CARGO_TARGET_DIR:-$here/toys/target}
mkdir -p "$out/plans"
cd "$here/toys"
cargo build --release -q -p flamingos --bin flamingos-check
plans=("$@")
if [ ${#plans[@]} -eq 0 ]; then
  plans=(flamingos/plans/*.json)
fi
for plan in "${plans[@]}"; do
  name=$(basename "$plan" .json)
  rm -rf "${out:?}/${name:?}"
  cp "$plan" "$out/plans/"
  "$target/release/flamingos-check" play "$plan" "$out/$name" | tail -2
  if [ -d "$out/$name/film" ]; then
    bash "$here/tools/toys/film.sh" "$out/$name" "$plan" >/dev/null
    rm -rf "${out:?}/${name:?}/film"
  fi
  python3 - "$out/$name" <<'PY'
import sys
from pathlib import Path
from PIL import Image
d = Path(sys.argv[1])
shots = sorted(p for p in d.glob('*.png') if p.stem[0].isdigit() or p.stem[0].isalpha() and p.stem not in ('sheet', 'shots'))
if shots:
    ims = [Image.open(p).convert('RGB') for p in shots]
    w, h = ims[0].size[0] // 3, ims[0].size[1] // 3
    sheet = Image.new('RGB', (w * len(ims), h), 'white')
    for i, im in enumerate(ims):
        sheet.paste(im.resize((w, h)), (i * w, 0))
    sheet.save(d / 'shots.png')
PY
done
