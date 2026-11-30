#!/usr/bin/env bash
# Terra's APK opened in a running Android emulator (or a phone on adb): the launch a Linux check can't make. It
# installs and launches the app, then opens a toy (the intent's `toy` extra, as a touch on its light would) and its
# info button, and fails if the app is gone or never started its toy. <out-dir> keeps what it saw: logcat's
# `terra` lines (the kit's launch steps, its GPU errors), any crash, and screenshots: `earth.png` at rest, `toy.png`
# inside the toy, `sheet.png` with its sheet up.
#
#     bash tools/toys/android_launch.sh <apk> [out-dir] [toy]      # adb on PATH, one device; toy: murmuration
#
# CI's apk job runs it in an x86_64 emulator on Linux (toys.yml). What it can't vouch for: a phone's own GPU
# (the emulator's is SwiftShader, so the toy runs on OpenGL ES there) and its memory: a phone's logcat stays the
# last word.
set -euo pipefail
APK="${1:?usage: android_launch.sh <apk> [out-dir] [toy]}"
OUT="${2:-out/android}"
TOY="${3:-murmuration}"
PKG=com.pbordjadze.terraincognita
mkdir -p "$OUT"
adb wait-for-device
adb install -r "$APK" > /dev/null
adb logcat -c
shot() { adb exec-out screencap -p > "$OUT/$1"; }
alive() {
  if ! adb shell pidof "$PKG" > /dev/null; then
    echo "the app is gone ($1)"
    adb logcat -d > "$OUT/logcat.txt"
    grep -E "terra|FATAL|AndroidRuntime" "$OUT/logcat.txt" | tail -40
    exit 1
  fi
}
adb shell am start -W -n "$PKG/.MainActivity" > /dev/null
sleep 25
alive "after launch"
shot earth.png
adb shell am force-stop "$PKG"
adb shell am start -W -n "$PKG/.MainActivity" --es toy "$TOY" > /dev/null
sleep 25
alive "in $TOY"
shot toy.png
# the info button: the screen's top right, 12 dp in from the safe area and 24 dp to its middle
SIZE="$(adb shell wm size | awk '/Physical/ {print $3}')"; W="${SIZE%x*}"
DPI="$(adb shell wm density | awk '/Physical/ {print $3}')"
TOP="$(adb shell dumpsys window | grep -o 'statusBars.*frame=\[[0-9]*,[0-9]*\]\[[0-9]*,[0-9]*\]' | head -1 | grep -o '\]\[[0-9]*,[0-9]*\]' | grep -o ',[0-9]*' | tr -d , || true)"
python3 - "$W" "$DPI" "${TOP:-0}" > "$OUT/tap.txt" <<'PY'
import sys
w, dpi, top = (int(x or 0) for x in sys.argv[1:4])
d = dpi / 160
print(int(w - 36 * d), int(top + 36 * d))
PY
read -r X Y < "$OUT/tap.txt"
adb shell input tap "$X" "$Y"
sleep 6
alive "with the sheet"
shot sheet.png
adb logcat -d > "$OUT/logcat.txt"
grep -i "terra" "$OUT/logcat.txt" | head -60 > "$OUT/terra-log.txt" || true
if ! grep -q "the toy started" "$OUT/logcat.txt"; then
  echo "Terra never started its toy:"; tail -20 "$OUT/terra-log.txt"; exit 1
fi
# (the kit's own "gpu: <adapter>; max buffer ..." line is the device it got, not an error)
ERRORS="$(grep -E "gpu: |did not start|panic" "$OUT/terra-log.txt" | grep -v "max buffer" || true)"
if [ -n "$ERRORS" ]; then
  echo "Terra logged a GPU error or a panic:"; echo "$ERRORS"; exit 1
fi
echo "Terra ran on $(adb shell getprop ro.product.model) (Android $(adb shell getprop ro.build.version.release)):"
grep -E "launch:" "$OUT/terra-log.txt" | head -5
