#!/usr/bin/env bash
# Weavers' evidence for a critic, at half the phone's size, each film with its sound: the alone plan
# (alone.mp4), the together plan's two phones side by side (together.mp4) and the leaving plan's
# (leaving.mp4), and four stills (alone at the mob; both phones at the mob, at the dawn's new chamber, and
# at night after the friend has gone). Each film's frames are deleted once it is encoded.
#
#     bash tools/toys/weavers/evidence.sh <check binary> <out dir> [scratch dir] [name prefix, e.g. r3-]
set -euo pipefail
BIN="$1"; OUT="$2"; S="${3:-/tmp/weavers-evidence}"; P="${4:-}"
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
PLANS="$ROOT/toys/weavers/plans"
mkdir -p "$OUT" "$S"
cd "$ROOT/toys"
half=(--size 590x1278 --ppp 1.5)
x264=(-c:v libx264 -crf 30 -preset slow -pix_fmt yuv420p -c:a aac -b:a 96k -shortest)

rm -rf "$S/alone"
"$BIN" play "$PLANS/alone.json" "$S/alone" "${half[@]}" | grep -E "loudness|touches" || true
ffmpeg -loglevel error -y -framerate 12 -i "$S/alone/film/%04d.png" -i "$S/alone/audio.wav" "${x264[@]}" \
  "$OUT/${P}alone.mp4"
cp "$S/alone/mob.png" "$OUT/${P}still-1-alone-mob.png"
rm -rf "$S/alone/film"

both() {
  local plan="$1" film="$2"
  rm -rf "${S:?}/$plan"
  "$BIN" play "$PLANS/$plan.json" "$S/$plan" "${half[@]}" | grep -E "loudness|touches" || true
  ffmpeg -loglevel error -y -framerate 12 -i "$S/$plan/film/%04d.png" -framerate 12 \
    -i "$S/$plan/friend/film/%04d.png" -i "$S/$plan/audio.wav" \
    -filter_complex "[0:v][1:v]hstack=inputs=2[v]" -map "[v]" -map 2:a "${x264[@]}" "$OUT/${P}$film.mp4"
  rm -rf "$S/$plan/film" "$S/$plan/friend/film"
}
both together together
both leaving leaving
python3 - "$S" "$OUT" "$P" <<'PY'
import sys
from PIL import Image
s, out, pre = sys.argv[1], sys.argv[2], sys.argv[3]
for plan, shot, name in (('together', 'mobbing', 'still-2-together-mob'),
                         ('together', 'opened', 'still-3-together-dawn'),
                         ('leaving', 'night', 'still-4-leaving-night')):
    a, b = Image.open(f'{s}/{plan}/{shot}.png'), Image.open(f'{s}/{plan}/friend/{shot}.png')
    m = Image.new('RGB', (a.width + b.width + 6, a.height), 'white')
    m.paste(a, (0, 0))
    m.paste(b, (a.width + 6, 0))
    m.save(f'{out}/{pre}{name}.png')
PY
ls -l "$OUT"
