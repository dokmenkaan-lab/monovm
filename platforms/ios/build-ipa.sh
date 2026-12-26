#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
IOS_DIR="$ROOT_DIR/platforms/ios"
OUT_DIR="$ROOT_DIR/dist"
mkdir -p "$OUT_DIR"

echo "==> Building monovm-core for aarch64-apple-ios"
rustup target add aarch64-apple-ios
cargo build --manifest-path "$ROOT_DIR/Cargo.toml" -p monovm-core --release --target aarch64-apple-ios

echo "==> Generating Xcode project via xcodegen"
cd "$IOS_DIR"
xcodegen generate

echo "==> Building unsigned iOS/iPadOS app bundle for sideloading"
xcodebuild \
  -project MonoVM.xcodeproj \
  -scheme MonoVM \
  -configuration Release \
  -sdk iphoneos \
  -derivedDataPath "$IOS_DIR/build" \
  CODE_SIGNING_ALLOWED=NO \
  CODE_SIGNING_REQUIRED=NO \
  CODE_SIGN_IDENTITY="" \
  build

APP_PATH="$IOS_DIR/build/Build/Products/Release-iphoneos/MonoVM.app"
PAYLOAD_DIR="$IOS_DIR/build/Payload"
rm -rf "$PAYLOAD_DIR"
mkdir -p "$PAYLOAD_DIR"
cp -R "$APP_PATH" "$PAYLOAD_DIR/MonoVM.app"

echo "==> Packaging sideloadable IPA (AltStore / SideStore / TrollStore)"
cd "$IOS_DIR/build"
zip -qr "$OUT_DIR/monovm-ios-sideload.ipa" Payload
echo "Created $OUT_DIR/monovm-ios-sideload.ipa"
