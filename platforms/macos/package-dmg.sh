#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
MAC_DIR="$ROOT_DIR/platforms/macos"
OUT_DIR="$ROOT_DIR/dist"
STAGE_DIR="$OUT_DIR/macos-dmg-stage"
APP_DIR="$STAGE_DIR/MonoVM.app"

mkdir -p "$OUT_DIR"
rm -rf "$STAGE_DIR"

echo "==> Building monovm release binary for macOS"
cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --release --bin monovm

mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"
cp "$MAC_DIR/Info.plist" "$APP_DIR/Contents/Info.plist"
cp "$ROOT_DIR/target/release/monovm" "$APP_DIR/Contents/MacOS/monovm"

cat > "$APP_DIR/Contents/MacOS/monovm-launcher" <<'EOF'
#!/usr/bin/env bash
DIR="$(cd "$(dirname "$0")" && pwd)"
"$DIR/monovm" ui 127.0.0.1:7420 >/tmp/monovm.log 2>&1 &
sleep 0.5
open "http://127.0.0.1:7420"
wait
EOF
chmod +x "$APP_DIR/Contents/MacOS/monovm-launcher" "$APP_DIR/Contents/MacOS/monovm"

# Ad-hoc sign with hypervisor entitlement for local Apple Silicon / Intel execution
codesign --force --sign - --entitlements "$MAC_DIR/entitlements.plist" "$APP_DIR/Contents/MacOS/monovm" || true
codesign --force --sign - --entitlements "$MAC_DIR/entitlements.plist" "$APP_DIR" || true

ln -s /Applications "$STAGE_DIR/Applications"

DMG_PATH="$OUT_DIR/monovm-macos.dmg"
rm -f "$DMG_PATH"
hdiutil create -volname "MonoVM" -srcfolder "$STAGE_DIR" -ov -format UDZO "$DMG_PATH"
echo "Created $DMG_PATH"
