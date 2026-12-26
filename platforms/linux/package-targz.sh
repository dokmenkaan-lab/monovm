#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
OUT_DIR="$ROOT_DIR/dist"
ARCH="$(uname -m)"
PKG_NAME="monovm-linux-${ARCH}"
STAGE_DIR="$OUT_DIR/$PKG_NAME"

mkdir -p "$OUT_DIR"
rm -rf "$STAGE_DIR"
mkdir -p "$STAGE_DIR/bin" "$STAGE_DIR/share/applications"

echo "==> Building monovm release binary for Linux ($ARCH)"
cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --release --bin monovm

cp "$ROOT_DIR/target/release/monovm" "$STAGE_DIR/bin/monovm"
cp "$ROOT_DIR/platforms/linux/monovm.desktop" "$STAGE_DIR/share/applications/monovm.desktop"
cp "$ROOT_DIR/README.md" "$STAGE_DIR/README.md" 2>/dev/null || true

cat > "$STAGE_DIR/install.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
PREFIX="${PREFIX:-$HOME/.local}"
mkdir -p "$PREFIX/bin" "$PREFIX/share/applications"
install -m 755 "$(dirname "$0")/bin/monovm" "$PREFIX/bin/monovm"
install -m 644 "$(dirname "$0")/share/applications/monovm.desktop" "$PREFIX/share/applications/monovm.desktop"
echo "Installed monovm to $PREFIX/bin/monovm"
EOF
chmod +x "$STAGE_DIR/install.sh" "$STAGE_DIR/bin/monovm"

TAR_PATH="$OUT_DIR/${PKG_NAME}.tar.gz"
tar -C "$OUT_DIR" -czf "$TAR_PATH" "$PKG_NAME"
rm -rf "$STAGE_DIR"
echo "Created $TAR_PATH"
