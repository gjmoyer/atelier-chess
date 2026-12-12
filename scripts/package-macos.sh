#!/usr/bin/env bash
set -euo pipefail

# Build a double-clickable macOS .app around the release binary.
# Usage: ./scripts/package-macos.sh
cd "$(dirname "$0")/.."

APP_NAME="Atelier Chess"
BUNDLE_ID="studio.atelier.chess"
BIN_NAME="atelier-chess"
DIST="dist"
APP="$DIST/$APP_NAME.app"

echo "Building release binary..."
cargo build --release

echo "Preparing icon..."
ICON_TMP="$(mktemp -d)"
trap 'rm -rf "$ICON_TMP"' EXIT
ICONSET="$ICON_TMP/AtelierChess.iconset"
mkdir -p "$ICONSET"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" assets/icon.png --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z "$double" "$double" assets/icon.png --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AtelierChess.icns"

cp "target/release/$BIN_NAME" "$APP/Contents/MacOS/$BIN_NAME"
cp -R assets "$APP/Contents/Resources/assets"
# Runtime textures load from the mipmapped DDS copies; the PNG originals
# (regeneration sources for tools/gen_assets.py) stay in the repo only.
for base in wood_maple wood_rosewood wood_frame stone_dark wood_piece_light wood_piece_dark; do
  rm -f "$APP/Contents/Resources/assets/textures/$base.png"
done
cp -R licenses "$APP/Contents/Resources/licenses"
cp README.md "$APP/Contents/Resources/README.md"
cp LICENSE "$APP/Contents/Resources/LICENSE"
cp -R screenshots "$APP/Contents/Resources/screenshots"

VERSION="$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>CFBundleExecutable</key><string>$BIN_NAME</string>
    <key>CFBundleIconFile</key><string>AtelierChess</string>
    <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleName</key><string>$APP_NAME</string>
    <key>CFBundleDisplayName</key><string>$APP_NAME</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$VERSION</string>
    <key>CFBundleVersion</key><string>$VERSION</string>
    <key>LSMinimumSystemVersion</key><string>12.0</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.board-games</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSRequiresAquaSystemAppearance</key><false/>
</dict>
</plist>
PLIST

printf 'APPL????' > "$APP/Contents/PkgInfo"
codesign --force --deep --sign - "$APP" >/dev/null

echo "Built $APP"
du -sh "$APP"
