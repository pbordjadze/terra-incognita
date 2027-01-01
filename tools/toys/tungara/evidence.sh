#!/bin/bash
# Túngara's evidence: plays a plan small and lays chosen shots side by side, or films two
# phones side by side with the main phone's sound.
#
#   bash tools/toys/tungara/evidence.sh sheet <plan.json> <out-dir> <shot.png>...   # -> <out-dir>/sheet.png
#   bash tools/toys/tungara/evidence.sh pair <out-dir> <together.mp4>   # <out-dir>: a play of plans/together.json (FPS=24)
#
# The check's film of a friend has no sound of its own (only the main phone is recorded); the
# main phone hears the friend's calls, so its sound goes under both pictures.
set -euo pipefail
cd "$(dirname "$0")/../../../toys"
case "${1:-}" in
sheet)
	plan=$2 out=$3
	shift 3
	cargo build --release -p tungara
	"${CARGO_TARGET_DIR:-target}/release/tungara-check" play "$plan" "$out" --size 390x844 --ppp 1
	inputs=()
	for s in "$@"; do inputs+=(-i "$out/$s"); done
	ffmpeg -loglevel error -y "${inputs[@]}" -filter_complex "hstack=inputs=$#" "$out/sheet.png"
	;;
pair)
	out=$2
	fps=${FPS:-24}
	ffmpeg -loglevel error -y -framerate "$fps" -i "$out/film/%04d.png" \
		-framerate "$fps" -i "$out/friend/film/%04d.png" -i "$out/audio.wav" \
		-filter_complex "[0:v]scale=-2:720[a];[1:v]scale=-2:720[b];[a][b]hstack=inputs=2[v]" \
		-map "[v]" -map 2:a -c:v libx264 -crf 28 -pix_fmt yuv420p -c:a aac -b:a 128k -shortest "$3"
	;;
*)
	sed -n '2,10p' "$0"
	exit 1
	;;
esac
