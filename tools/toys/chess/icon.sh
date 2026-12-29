#!/usr/bin/env bash
# Draws Chess at Uig's placeholder icon into toys/chess/icon.png (toys/chess/examples/icon.rs: the ivory
# queen on card). The name and the final icon are the owner's.
#
#     bash tools/toys/chess/icon.sh
set -euo pipefail
root="$(cd "$(dirname "$0")/../../.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
(cd "$root/toys" && cargo run -q --release -p chess --example icon -- "$tmp/icon.pgm")
python3 -c "import sys; from PIL import Image; Image.open(sys.argv[1]).convert('RGB').save(sys.argv[2])" \
  "$tmp/icon.pgm" "$root/toys/chess/icon.png"
echo "toys/chess/icon.png"
