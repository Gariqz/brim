#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

INSTALL_APPS_DIR="${HOME}/Applications"
LAUNCH_AFTER=1
INSTALL_CLI_LINK=1

while [[ $# -gt 0 ]]; do
  case "$1" in
    --prefix)
      INSTALL_APPS_DIR="$2"
      shift 2
      ;;
    --no-launch)
      LAUNCH_AFTER=0
      shift
      ;;
    --skip-cli-symlink)
      INSTALL_CLI_LINK=0
      shift
      ;;
    -h|--help)
      cat <<'EOF'
Usage: scripts/install-macos.sh [options]

Builds brim-cli and BrimMac (release), assembles ~/Applications/Brim.app,
ad-hoc codesigns the bundle, and launches Brim.

Options:
  --prefix <dir>       Install .app into <dir> (default: ~/Applications)
  --no-launch          Do not open Brim.app after installation
  --skip-cli-symlink   Do not link brim-cli into ~/.local/bin/brim-cli
  -h, --help           Show this help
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
  echo "error: install-macos.sh must be run on macOS." >&2
  exit 1
fi

for cmd in cargo swift codesign; do
  if ! command -v "$cmd" >/dev/null 2>&1; then
    echo "error: required tool '$cmd' not found in PATH." >&2
    exit 1
  fi
done

build_icns() {
  local src_png="$1"
  local out_icns="$2"
  local tmp_iconset
  tmp_iconset="$(mktemp -d "${TMPDIR:-/tmp}/brim-iconset.XXXXXX")"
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

echo "==> Building brim-cli (release)..."
(cd "$ROOT" && cargo build --release -p brim-cli)
CARGO_OUT_BASE="${CARGO_TARGET_DIR:-$ROOT/target}"
CLI_BIN="$CARGO_OUT_BASE/release/brim-cli"
if [[ ! -x "$CLI_BIN" ]]; then
  echo "error: expected brim-cli binary at $CLI_BIN" >&2
  exit 1
fi

echo "==> Building Brim (SwiftPM release)..."
swift build --package-path "$ROOT/macos" -c release --product Brim
SWIFT_BIN_DIR="$(swift build --package-path "$ROOT/macos" -c release --show-bin-path)"
APP_BIN="$SWIFT_BIN_DIR/Brim"
if [[ ! -x "$APP_BIN" ]]; then
  echo "error: expected Brim binary at $APP_BIN" >&2
  exit 1
fi

APP_DIR="$INSTALL_APPS_DIR/Brim.app"
CONTENTS_DIR="$APP_DIR/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"

if pgrep -x "Brim" >/dev/null 2>&1; then
  echo "==> Stopping running Brim instance..."
  pkill -x "Brim" || true
  sleep 0.4
fi

echo "==> Assembling $APP_DIR..."
mkdir -p "$INSTALL_APPS_DIR"
rm -rf "$APP_DIR"
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR/logos"

cp "$APP_BIN" "$MACOS_DIR/Brim"
cp "$CLI_BIN" "$MACOS_DIR/brim-cli"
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

echo "==> Codesigning ad-hoc..."
codesign --force --deep --sign - "$APP_DIR"

if [[ "$INSTALL_CLI_LINK" -eq 1 ]]; then
  mkdir -p "${HOME}/.local/bin"
  ln -sf "$MACOS_DIR/brim-cli" "${HOME}/.local/bin/brim-cli"
  echo "==> Linked ~/.local/bin/brim-cli -> $MACOS_DIR/brim-cli"
fi

echo ""
echo "Installed Brim to: $APP_DIR"
echo "Test CLI discovery: \"$MACOS_DIR/brim-cli\" doctor"

if [[ "$LAUNCH_AFTER" -eq 1 ]]; then
  echo "==> Launching Brim..."
  open "$APP_DIR"
fi
