#!/usr/bin/env bash
# Terra's APK opened in a running Android emulator (or a phone on adb): the launch a Linux check can't make. It
# installs and launches the app, then opens a toy (the intent's `toy` extra, as a touch on its light would) and its
# info button, and fails if the app is gone or never started its toy. <out-dir> keeps what it saw: logcat's
# `terra` lines (the kit's launch steps, its GPU errors), any crash, and screenshots: `earth.png` at rest, `toy.png`
# inside the toy, `sheet.png` with its sheet up; and the frames' pacing, a finger dragged for 4 s on the Earth and
# in the toy (`pace-earth.txt`, `pace-toy.txt`: SurfaceFlinger's present times for Terra's surface, summed up in
# the log as the median frame, the frames that missed a vsync and the worst; reported, never a failure, since the
# emulator draws on SwiftShader).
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
# Terra's frames presented while a finger drags across the middle for 4 s, from SurfaceFlinger's record of its
# surface (its last 127 frames): reported, never failing
pace() {
  local layer size w h
  adb shell dumpsys SurfaceFlinger --list | tr -d '\r' > "$OUT/layers-$1.txt" || true
  # (the layer that holds the frames: BLAST's, where there is one, not the SurfaceView's container)
  layer="$(grep -m1 "^SurfaceView\[$PKG.*(BLAST)" "$OUT/layers-$1.txt" || grep -m1 "^SurfaceView\[$PKG" "$OUT/layers-$1.txt" || true)"
  if [ -z "$layer" ]; then echo "pacing ($1): no SurfaceView layer of Terra's found"; return 0; fi
  echo "pacing ($1): layer $layer"
  size="$(adb shell wm size | awk '/Physical/ {print $3}' | tr -d '\r')"; w="${size%x*}"; h="${size#*x}"
  adb shell "dumpsys SurfaceFlinger --latency-clear '$layer'" > /dev/null 2>&1 || true
  adb shell input swipe $((w / 4)) $((h / 2)) $((w * 3 / 4)) $((h * 2 / 3)) 4000 || true
  adb shell "dumpsys SurfaceFlinger --latency '$layer'" | tr -d '\r' > "$OUT/pace-$1.txt" || true
  python3 - "$OUT/pace-$1.txt" "$1" <<'PY' || true
import sys
rows = [line.split() for line in open(sys.argv[1]) if line.strip()]
period = int(rows[0][0]) if rows and len(rows[0]) == 1 else 0
shown = sorted(int(r[1]) for r in rows[1:] if len(r) == 3 and 0 < int(r[1]) < 2**62)
gaps = [(b - a) / 1e6 for a, b in zip(shown, shown[1:]) if b > a]
if not gaps or not period:
    print(f"pacing ({sys.argv[2]}): no frames recorded")
else:
    vsync = period / 1e6
    late = sum(g > 1.5 * vsync for g in gaps)
    print(f"pacing ({sys.argv[2]}): {len(gaps)} frames, median {sorted(gaps)[len(gaps) // 2]:.1f} ms, "
          f"{late} missed a vsync ({vsync:.1f} ms), worst {max(gaps):.1f} ms")
PY
}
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
pace earth
adb shell am force-stop "$PKG"
adb shell am start -W -n "$PKG/.MainActivity" --es toy "$TOY" > /dev/null
sleep 25
alive "in $TOY"
shot toy.png
pace toy
alive "dragged in $TOY"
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
