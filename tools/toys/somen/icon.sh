#!/usr/bin/env bash
# Sōmen's placeholder icon (toys/somen/icon.png, 1024 px): the toy's own frame, the guests along the flume
# with a bundle in the water, played by its check and cut square round them (the name and the final icon
# are the owner's).
#
#     bash tools/toys/somen/icon.sh        (builds the check; CARGO_TARGET_DIR is honoured)
set -euo pipefail
root="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
cat > "$out/icon.json" <<'PLAN'
{ "size": [1180, 2556], "ppp": 3, "seconds": 4.2, "fps": 24, "native_chrome": true, "events": [], "shots": [{ "t": 4.0, "name": "icon" }] }
PLAN
cd "$root/toys"
python3 "$root/tools/toys/assets.py" somen --link > /dev/null
cargo run --release -q -p somen --bin somen-check -- play "$out/icon.json" "$out/shots" --no-tap-check > /dev/null
python3 - "$out/shots/icon.png" "$root/toys/somen/icon.png" <<'PY'
import sys
from PIL import Image
im = Image.open(sys.argv[1]).convert('RGB')
w, h = im.size
side = int(w * 0.92)
x0 = (w - side) // 2
y0 = int(h * 0.62) - side // 2
im.crop((x0, y0, x0 + side, y0 + side)).resize((1024, 1024), Image.LANCZOS).save(sys.argv[2])
PY
echo "wrote toys/somen/icon.png"
