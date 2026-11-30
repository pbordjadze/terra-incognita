#!/usr/bin/env bash
# Builds Terra for Android: the Rust library (toys/terra-android) for each ABI with cargo-ndk into the app's
# jniLibs, Terra's data (tools/toys/assets.py) into its assets/data, its icon, then the APK with Gradle.
# Linux or macOS with a JDK 17+, the Android SDK (ANDROID_HOME) with an NDK, rustup's Android targets and
# cargo-ndk (`cargo install cargo-ndk`).
#
#     BUILD=<n> bash toys/android/build.sh [out-dir]          # <out>/terra.apk, version 1.0.<n>, code <n>
#     ABIS="arm64-v8a" bash toys/android/build.sh             # one ABI (default: arm64-v8a and x86_64, the emulator's)
#
# The APK is signed with the debug key until a release key exists, so anyone can install it.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="$(python3 -c "import os,sys; print(os.path.abspath(sys.argv[1]))" "${1:-$ROOT/toys/build/terra/android}")"
BUILD="${BUILD:-1}"
ABIS="${ABIS:-arm64-v8a x86_64}"
APP="$ROOT/toys/android/app/src/main"
: "${ANDROID_HOME:?set ANDROID_HOME to the Android SDK}"
if [ -z "${ANDROID_NDK_HOME:-}" ]; then
  ANDROID_NDK_HOME="$(find "$ANDROID_HOME/ndk" -mindepth 1 -maxdepth 1 -type d | sort -V | tail -1)"
  export ANDROID_NDK_HOME
fi
mkdir -p "$OUT"
echo "== rust: terra-android ($ABIS, release; NDK $(basename "$ANDROID_NDK_HOME"))"
rm -rf "$APP/jniLibs"
TARGETS=()
for abi in $ABIS; do TARGETS+=(-t "$abi"); done
(cd "$ROOT/toys" && cargo ndk "${TARGETS[@]}" --platform 26 -o "$APP/jniLibs" build --release -p terra-android)
echo "== data and icon"
rm -rf "$APP/assets/data"
python3 "$ROOT/tools/toys/assets.py" terra "$APP/assets/data"
# the 1024 px icon as it is, once (density-free): Android scales it for the launcher
mkdir -p "$APP/res/drawable-nodpi"
cp "$ROOT/toys/terra/icon.png" "$APP/res/drawable-nodpi/ic_launcher.png"
echo "== gradle"
cd "$ROOT/toys/android"
./gradlew -q --no-daemon -PterraBuild="$BUILD" assembleRelease
cp app/build/outputs/apk/release/app-release.apk "$OUT/terra.apk"
ls -l "$OUT/terra.apk"
