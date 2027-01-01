#!/usr/bin/env bash
# Flying Fish's quick look: builds the check, plays one plan and lays chosen shots side by side at half
# size in one sheet, to judge a change by eye.
#   bash tools/toys/flyingfish/look.sh <plan.json> <out-dir> [shot names...]
# (CARGO_TARGET_DIR is honoured; the sheet is <out-dir>/sheet.png.)
set -euo pipefail
plan=$(realpath "$1")
out=$(realpath -m "$2")
shift 2
here=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$here/toys"
cargo build --release -q -p flyingfish --bin flyingfish-check
bin="${CARGO_TARGET_DIR:-$here/toys/target}/release/flyingfish-check"
rm -rf "$out"
"$bin" play "$plan" "$out" | grep -E "loudness|worst|FAIL|WARN|error" || true
python3 - "$out" "$@" <<'PY'
import sys
from pathlib import Path
from PIL import Image
out = Path(sys.argv[1])
names = sys.argv[2:] or sorted(p.stem for p in out.glob('*.png') if '.stretch' not in p.name)
ims = [Image.open(out / f'{n}.png') for n in names]
w, h = ims[0].size
sheet = Image.new('RGB', (w // 2 * len(ims), h // 2))
for i, im in enumerate(ims):
    sheet.paste(im.resize((w // 2, h // 2)), (i * w // 2, 0))
sheet.save(out / 'sheet.png')
PY
