#!/usr/bin/env bash
# Pteroptyx's gates in one run, logged as it goes: the monkey (chaos, seeds 1-3, 30 s), then every plan
# played (with the touch check), each film made into an MP4 (the friend's beside it for a together plan,
# both phones' sound mixed, as together.mp4) and its frames deleted at once, so a full run needs little
# disk. `plays` skips the monkey; PLANS picks; FLAGS goes to each play (HALF=1: half size, for evidence).
#
#     CARGO_TARGET_DIR=<yours> cargo build --release -p pteroptyx --bin pteroptyx-check
#     HALF=1 bash tools/toys/pteroptyx/gates.sh <out-dir> [plays]
set -euo pipefail
here=$(cd "$(dirname "$0")/../../.." && pwd)
out=$(realpath -m "$1")
B=${CARGO_TARGET_DIR:-$here/toys/target}/release/pteroptyx-check
cd "$here/toys"
mkdir -p "$out"
flags=${FLAGS:-}
[ "${HALF:-}" = 1 ] && flags="$flags --size 590x1278 --ppp 1.5"
if [ "${2:-}" != plays ]; then
  echo "== chaos"; nice "$B" chaos --seeds 1,2,3 --seconds 30 2>&1 | tail -4
fi
for p in ${PLANS:-pteroptyx/plans/*.json}; do
  n=$(basename "$p" .json); echo "== play $n"; rm -rf "${out:?}/$n"
  # the flags are words of their own
  # shellcheck disable=SC2086
  nice "$B" play "$p" "$out/$n" $flags 2>&1 | grep -E "WARN|FAIL|worst frame" || true
  if [ -d "$out/$n/film" ]; then bash "$here/tools/toys/film.sh" "$out/$n" "$p" >/dev/null 2>&1; fi
  if [ -d "$out/$n/friend/film" ]; then
    # the friend's film at the same rate film.sh gives this phone's (a frame every film.every), so the two
    # stay frame for frame side by side
    fps=$(python3 -c 'import json, sys; e = json.load(open(sys.argv[1]))["film"]["every"]; print(f"{1 / e:g}")' "$p")
    ffmpeg -loglevel error -y -framerate "$fps" -i "$out/$n/friend/film/%04d.png" \
      -vf "scale='min(1080,iw)':-2" -c:v libx264 -pix_fmt yuv420p "$out/$n/friend.mp4"
    rm -rf "$out/$n/friend/film"
    if [ -f "$out/$n/film.mp4" ]; then
      # (both re-timed alike, a frame every film.every in ten-thousandths, so hstack pairs frame with frame)
      step=$(python3 -c 'import json, sys; print(round(json.load(open(sys.argv[1]))["film"]["every"] * 10000))' "$p")
      pair="[0:v]settb=1/10000,setpts=N*${step}[a];[1:v]settb=1/10000,setpts=N*${step}[b];[a][b]hstack=2[v]"
      sound=(-filter_complex "$pair" -map "[v]")
      if [ -f "$out/$n/friend/audio.wav" ]; then
        sound=(-i "$out/$n/friend/audio.wav" -filter_complex "$pair;[0:a][2:a]amix=inputs=2:normalize=0[m]" -map "[m]" -map "[v]" -c:a aac -shortest)
      elif ffprobe -v error -select_streams a -show_entries stream=index -of csv=p=0 "$out/$n/film.mp4" | grep -q .; then
        sound+=(-map 0:a -c:a copy)
      fi
      ffmpeg -loglevel error -y -i "$out/$n/film.mp4" -i "$out/$n/friend.mp4" "${sound[@]}" \
        -c:v libx264 -pix_fmt yuv420p "$out/$n/together.mp4"
    fi
  fi
  rm -rf "$out/$n/film"
done
