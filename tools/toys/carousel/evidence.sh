#!/usr/bin/env bash
# Carousel's evidence for a critic, at half the phone's size: the start plan alone (alone.mp4), the
# together plan's two phones side by side (together.mp4), its last fourteen seconds, the friend leaving
# (leaving.mp4), each with its sound, and four stills (alone; and both phones at the friend's slap, at the
# boil and as the friend leaves). Each film's frames are deleted once it is encoded.
#
#     bash tools/toys/carousel/evidence.sh <check binary> <out dir> [scratch dir] [name prefix, e.g. r2-]
set -euo pipefail
BIN="$1"; OUT="$2"; S="${3:-/tmp/carousel-evidence}"; P="${4:-}"
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
PLANS="$ROOT/toys/carousel/plans"
mkdir -p "$OUT" "$S"
cd "$ROOT/toys"
half=(--size 590x1278 --ppp 1.5)
enc() { ffmpeg -loglevel error -y -framerate 24 -i "$1/%04d.png" "${@:3}" -c:v libx264 -crf 30 -preset slow -pix_fmt yuv420p "$2"; }

rm -rf "$S/start"
"$BIN" play "$PLANS/start.json" "$S/start" "${half[@]}" | grep -E "loudness|touches" || true
enc "$S/start/film" "$OUT/${P}alone.mp4" -i "$S/start/audio.wav" -c:a aac -b:a 96k -shortest
cp "$S/start/006.00.png" "$OUT/${P}still-alone.png"
rm -rf "$S/start/film"

rm -rf "$S/together"
"$BIN" play "$PLANS/together.json" "$S/together" "${half[@]}" | grep -E "loudness|touches" || true
ffmpeg -loglevel error -y -framerate 24 -i "$S/together/film/%04d.png" -framerate 24 -i "$S/together/friend/film/%04d.png" \
  -i "$S/together/audio.wav" -filter_complex "[0:v][1:v]hstack=inputs=2[v]" -map "[v]" -map 2:a \
  -c:v libx264 -crf 30 -preset slow -pix_fmt yuv420p -c:a aac -b:a 96k -shortest "$OUT/${P}together.mp4"
ffmpeg -loglevel error -y -ss 28 -i "$OUT/${P}together.mp4" -c copy "$OUT/${P}leaving.mp4" 2>/dev/null \
  || ffmpeg -loglevel error -y -ss 28 -i "$OUT/${P}together.mp4" -c:v libx264 -crf 30 -c:a aac "$OUT/${P}leaving.mp4"
python3 - "$S/together" "$OUT" "$P" <<'PY'
import sys
from PIL import Image
d, out, pre = sys.argv[1], sys.argv[2], sys.argv[3]
for name, still in (('friend-slap', 'still-together-slap.png'), ('boil', 'still-together-boil.png'),
                    ('leaving', 'still-together-leaving.png')):
    a, b = Image.open(f'{d}/{name}.png'), Image.open(f'{d}/friend/{name}.png')
    m = Image.new('RGB', (a.width + b.width, a.height))
    m.paste(a, (0, 0)); m.paste(b, (a.width, 0))
    m.save(f'{out}/{pre}{still}')
PY
rm -rf "$S/together/film" "$S/together/friend/film"
ls -l "$OUT"
