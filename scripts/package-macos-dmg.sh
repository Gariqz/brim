#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

ARCH_MODE="universal"
OUT_DIR="$ROOT/dist"
VERSION=""
SIGN_IDENTITY="-"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --arch)
      ARCH_MODE="$2"
      shift 2
      ;;
    --output)
      OUT_DIR="$2"
      shift 2
      ;;
    --version)
      VERSION="$2"
      shift 2
      ;;
    --sign)
      SIGN_IDENTITY="$2"
      shift 2
      ;;
    -h|--help)
      cat <<'EOF'
Usage: scripts/package-macos-dmg.sh [options]

Packages Brim.app and creates a compressed macOS .dmg + .sha256 checksum.

Options:
  --arch <mode>      universal | host | arm64 | x86_64 (default: universal)
  --output <dir>     Output directory for DMG (default: ./dist)
  --version <ver>    Override version string (default: read from Cargo.toml)
  --sign <identity>  Codesign identity (default: "-" ad-hoc)
  -h, --help         Show this help
EOF
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 1
      ;;
  esac
done

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "error: package-macos-dmg.sh must be run on macOS." >&2
  exit 1
fi

for cmd in cargo swift codesign hdiutil lipo; do
  if ! command -v "$cmd" >/dev/null 2>&1; then
    echo "error: required tool '$cmd' not found in PATH." >&2
    exit 1
  fi
done

if [[ -z "$VERSION" ]]; then
  VERSION="$(awk -F'"' '/^version *= *"/ {print $2; exit}' "$ROOT/Cargo.toml")"
  VERSION="${VERSION:-0.3.0}"
fi

HOST_ARCH="$(uname -m)"
if [[ "$ARCH_MODE" == "host" ]]; then
  ARCH_MODE="$HOST_ARCH"
fi

CARGO_OUT_BASE="${CARGO_TARGET_DIR:-$ROOT/target}"

build_icns() {
  local src_png="$1"
  local out_icns="$2"
  local tmp_iconset
  tmp_iconset="$(mktemp -d "${TMPDIR:-/tmp}/brim-dmg-iconset.XXXXXX")"
  local iconset_dir="$tmp_iconset/AppIcon.iconset"
  mkdir -p "$iconset_dir"

  local sizes=(16 32 128 256 512)
  for s in "${sizes[@]}"; do
    local s2=$((s * 2))
    sips -s format png -z "$s" "$s" "$src_png" --out "$iconset_dir/icon_${s}x${s}.png" >/dev/null
    sips -s format png -z "$s2" "$s2" "$src_png" --out "$iconset_dir/icon_${s}x${s}@2x.png" >/dev/null
  done

  iconutil -c icns "$iconset_dir" -o "$out_icns"
  rm -rf "$tmp_iconset"
}

ensure_rust_target() {
  local triple="$1"
  if command -v rustup >/dev/null 2>&1; then
    if ! rustup target list --installed | grep -qx "$triple"; then
      echo "==> Installing Rust target $triple..."
      rustup target add "$triple"
    fi
  fi
}

STAGE_ROOT="$(mktemp -d "${TMPDIR:-/tmp}/brim-dmg-stage.XXXXXX")"
cleanup() {
  rm -rf "$STAGE_ROOT"
}
trap cleanup EXIT

DMG_STAGE="$STAGE_ROOT/dmg"
APP_DIR="$DMG_STAGE/Brim.app"
CONTENTS_DIR="$APP_DIR/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"

mkdir -p "$MACOS_DIR" "$RESOURCES_DIR/logos" "$OUT_DIR"

if [[ "$ARCH_MODE" == "universal" ]]; then
  if [[ -n "${BRIM_CLI_BIN:-}" && -x "${BRIM_CLI_BIN:-}" ]]; then
    echo "==> Using prebuilt brim-cli from BRIM_CLI_BIN..."
    cp "$BRIM_CLI_BIN" "$MACOS_DIR/brim-cli"
  else
    echo "==> Building Universal (arm64 + x86_64) brim-cli..."
    ensure_rust_target "aarch64-apple-darwin"
    ensure_rust_target "x86_64-apple-darwin"

    (cd "$ROOT" && cargo build --release --target aarch64-apple-darwin -p brim-cli)
    (cd "$ROOT" && cargo build --release --target x86_64-apple-darwin -p brim-cli)

    lipo -create \
      "$CARGO_OUT_BASE/aarch64-apple-darwin/release/brim-cli" \
      "$CARGO_OUT_BASE/x86_64-apple-darwin/release/brim-cli" \
      -output "$MACOS_DIR/brim-cli"
  fi

  echo "==> Building Universal (arm64 + x86_64) Brim..."
  swift build --package-path "$ROOT/macos" -c release --arch arm64 --product Brim
  ARM_BIN_DIR="$(swift build --package-path "$ROOT/macos" -c release --arch arm64 --show-bin-path)"

  swift build --package-path "$ROOT/macos" -c release --arch x86_64 --product Brim
  X64_BIN_DIR="$(swift build --package-path "$ROOT/macos" -c release --arch x86_64 --show-bin-path)"

  lipo -create \
    "$ARM_BIN_DIR/Brim" \
    "$X64_BIN_DIR/Brim" \
    -output "$MACOS_DIR/Brim"

  DMG_ARCH_LABEL="universal"
else
  case "$ARCH_MODE" in
    arm64|aarch64)
      RUST_TRIPLE="aarch64-apple-darwin"
      SWIFT_ARCH="arm64"
      DMG_ARCH_LABEL="arm64"
      ;;
    x86_64)
      RUST_TRIPLE="x86_64-apple-darwin"
      SWIFT_ARCH="x86_64"
      DMG_ARCH_LABEL="x86_64"
      ;;
    *)
      echo "error: unsupported arch '$ARCH_MODE' (expected universal, host, arm64, or x86_64)" >&2
      exit 1
      ;;
  esac

  echo "==> Building $DMG_ARCH_LABEL brim-cli..."
  ensure_rust_target "$RUST_TRIPLE"
  (cd "$ROOT" && cargo build --release --target "$RUST_TRIPLE" -p brim-cli)
  cp "$CARGO_OUT_BASE/$RUST_TRIPLE/release/brim-cli" "$MACOS_DIR/brim-cli"

  echo "==> Building $DMG_ARCH_LABEL Brim..."
  swift build --package-path "$ROOT/macos" -c release --arch "$SWIFT_ARCH" --product Brim
  SWIFT_BIN_DIR="$(swift build --package-path "$ROOT/macos" -c release --arch "$SWIFT_ARCH" --show-bin-path)"
  cp "$SWIFT_BIN_DIR/Brim" "$MACOS_DIR/Brim"
fi

chmod +x "$MACOS_DIR/Brim" "$MACOS_DIR/brim-cli"
cp "$ROOT/macos/Resources/Info.plist" "$CONTENTS_DIR/Info.plist"
printf 'APPL????' > "$CONTENTS_DIR/PkgInfo"

if [[ -f "$ROOT/assets/brand/brim-icon-128.png" ]] && command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
  echo "==> Generating AppIcon.icns..."
  build_icns "$ROOT/assets/brand/brim-icon-128.png" "$RESOURCES_DIR/AppIcon.icns"
fi

if [[ -d "$ROOT/assets/logos" ]]; then
  cp "$ROOT/assets/logos/"*.png "$RESOURCES_DIR/logos/" 2>/dev/null || true
fi

echo "==> Codesigning Brim.app ($SIGN_IDENTITY)..."
codesign --force --deep --sign "$SIGN_IDENTITY" "$APP_DIR"

ln -s /Applications "$DMG_STAGE/Applications"

DMG_NAME="Brim-${VERSION}-macos-${DMG_ARCH_LABEL}.dmg"
DMG_PATH="$OUT_DIR/$DMG_NAME"
rm -f "$DMG_PATH" "${DMG_PATH}.sha256"

echo "==> Creating DMG $DMG_PATH..."
hdiutil create \
  -volname "Brim" \
  -srcfolder "$DMG_STAGE" \
  -ov \
  -format UDZO \
  "$DMG_PATH"

(cd "$OUT_DIR" && shasum -a 256 "$DMG_NAME" > "${DMG_NAME}.sha256")

echo ""
echo "Packaged DMG: $DMG_PATH"
echo "SHA-256 file: ${DMG_PATH}.sha256"
