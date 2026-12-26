#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
AND_DIR="$ROOT_DIR/platforms/android"
OUT_DIR="$ROOT_DIR/dist"
mkdir -p "$OUT_DIR" "$AND_DIR/app/src/main/jniLibs/arm64-v8a"

if command -v cargo-ndk >/dev/null 2>&1; then
  echo "==> Building libmonovm_core.so for arm64-v8a"
  cargo ndk -t arm64-v8a -o "$AND_DIR/app/src/main/jniLibs" build --manifest-path "$ROOT_DIR/Cargo.toml" -p monovm-core --release
fi

cd "$AND_DIR"
gradle assembleRelease
cp "$AND_DIR/app/build/outputs/apk/release/app-release-unsigned.apk" "$OUT_DIR/monovm-android.apk"
echo "Created $OUT_DIR/monovm-android.apk"
