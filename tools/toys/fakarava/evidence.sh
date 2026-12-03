#!/usr/bin/env bash
# A critic's evidence for Fakarava on a shared machine with little disk: every plan's shots at full size
# and, for a filmed plan, its film made from a half-size run whose frames are deleted once filmed (a full
# 20 s film at phone size is over a gigabyte of PNGs), and each shot again with the frame's chrome drawn on
# (<shot>.shell.png: the rules shot shows the rules sheet). Uses $CARGO_TARGET_DIR when set.
#
#     bash tools/toys/fakarava/evidence.sh <out-dir>
set -euo pipefail
out=$(realpath -m "$1")
here=$(cd "$(dirname "$0")/../../.." && pwd)
target=${CARGO_TARGET_DIR:-$here/toys/target}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$here/toys"
cargo build --release -q -p fakarava --bin fakarava-check
mkdir -p "$out/plans"
for plan in fakarava/plans/*.json; do
  name=$(basename "$plan" .json)
  rm -rf "${out:?}/${name:?}"
  cp "$plan" "$out/plans/"
  python3 - "$plan" "$tmp/full.json" "$tmp/half.json" <<'P'
import json
import sys
p = json.load(open(sys.argv[1]))
f = dict(p)
f.pop('film', None)
f['audio'] = False
json.dump(f, open(sys.argv[2], 'w'))
if 'film' in p:
    h = dict(p)
    h['size'] = [p['size'][0] // 4 * 2, p['size'][1] // 4 * 2]
    h['ppp'] = p['ppp'] / 2
    h['shots'] = []
    json.dump(h, open(sys.argv[3], 'w'))
else:
    open(sys.argv[3], 'w').write('')
P
  "$target/release/fakarava-check" play "$tmp/full.json" "$out/$name" | tail -1
  if [ -s "$tmp/half.json" ]; then
    "$target/release/fakarava-check" play "$tmp/half.json" "$tmp/$name" | tail -1
    bash "$here/tools/toys/film.sh" "$tmp/$name" "$tmp/half.json" >/dev/null
    mv "$tmp/$name/film.mp4" "$tmp/$name/sheet.png" "$out/$name/"
    if [ -f "$tmp/$name/audio.wav" ]; then mv "$tmp/$name/audio.wav" "$out/$name/"; fi
    rm -rf "${tmp:?}/${name:?}"
  fi
done
# the frame's chrome (the demo line, the rules sheet) drawn over every shot, as <shot>.shell.png
python3 "$here/tools/kit/shell_text.py" "$out" >/dev/null
