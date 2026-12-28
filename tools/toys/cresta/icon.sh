#!/usr/bin/env bash
# The Cresta Run's placeholder icon (toys/cresta/icon.png, 1024 px): the toy's own frame, a rider who
# knows the run going down the first straight, played square by its check (the name and the final icon
# are the owner's).
#
#     bash tools/toys/cresta/icon.sh        (builds the check; CARGO_TARGET_DIR is honoured)
set -euo pipefail
root="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
cat > "$out/icon.json" <<'PLAN'
{ "size": [1024, 1024], "ppp": 2.6, "seconds": 9.2, "fps": 24, "native_chrome": true, "events": [], "shots": [{ "t": 9.0, "name": "icon" }] }
PLAN
cd "$root/toys"
python3 "$root/tools/toys/assets.py" cresta --link > /dev/null
cargo run --release -q -p cresta --bin cresta-check -- play "$out/icon.json" "$out/shots" --no-tap-check > /dev/null
python3 - "$out/shots/icon.png" "$root/toys/cresta/icon.png" <<'PY'
import sys
from PIL import Image
Image.open(sys.argv[1]).convert('RGB').save(sys.argv[2])
PY
echo "wrote toys/cresta/icon.png"
