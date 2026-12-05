#!/usr/bin/env bash
set -euo pipefail

# Builds a native Universal macOS DBSutra.app (arm64 + x86_64), DMG, and PKG installer.
# Supports Apple Silicon (M1-M4) and Intel Macs running macOS 11.0+.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
DIST_DIR="$ROOT_DIR/dist/macos"
APP_BUNDLE="$DIST_DIR/DBSutra.app"
VERSION="${DBSUTRA_VERSION:-0.1.0}"
MODE="${1:-universal}" # pass "native" for host arch only, or "universal" for lipo fat binary

mkdir -p "$DIST_DIR"

if [[ "$MODE" == "universal" ]]; then
    echo "==> Building DBSutra for Apple Silicon (aarch64-apple-darwin)..."
    rustup target add aarch64-apple-darwin x86_64-apple-darwin || true
    MACOSX_DEPLOYMENT_TARGET=11.0 cargo build --release --target aarch64-apple-darwin -p dbsutra-app
    echo "==> Building DBSutra for Intel (x86_64-apple-darwin)..."
    MACOSX_DEPLOYMENT_TARGET=11.0 cargo build --release --target x86_64-apple-darwin -p dbsutra-app
    mkdir -p "$APP_BUNDLE/Contents/MacOS"
    lipo -create \
        "$ROOT_DIR/target/aarch64-apple-darwin/release/dbsutra" \
        "$ROOT_DIR/target/x86_64-apple-darwin/release/dbsutra" \
        -output "$APP_BUNDLE/Contents/MacOS/dbsutra"
else
    echo "==> Building DBSutra for host architecture..."
    cargo build --release -p dbsutra-app
    mkdir -p "$APP_BUNDLE/Contents/MacOS"
    cp "$ROOT_DIR/target/release/dbsutra" "$APP_BUNDLE/Contents/MacOS/dbsutra"
fi

chmod +x "$APP_BUNDLE/Contents/MacOS/dbsutra"
mkdir -p "$APP_BUNDLE/Contents/Resources"
cp "$ROOT_DIR/packaging/macos/Info.plist" "$APP_BUNDLE/Contents/Info.plist"
if command -v /usr/libexec/PlistBuddy >/dev/null 2>&1; then
    /usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $VERSION" "$APP_BUNDLE/Contents/Info.plist" || true
fi

# Generate ICNS from SVG/PNG if iconutil + sips are available
if [[ ! -f "$ROOT_DIR/packaging/assets/dbsutra-1024.png" ]] && command -v qlmanage >/dev/null 2>&1; then
    qlmanage -t -s 1024 -o "$DIST_DIR" "$ROOT_DIR/packaging/assets/dbsutra.svg" >/dev/null 2>&1 || true
    if [[ -f "$DIST_DIR/dbsutra.svg.png" ]]; then
        mv "$DIST_DIR/dbsutra.svg.png" "$ROOT_DIR/packaging/assets/dbsutra-1024.png"
    fi
fi
if [[ -f "$ROOT_DIR/packaging/assets/dbsutra-1024.png" ]] && command -v iconutil >/dev/null 2>&1; then
    ICONSET="$DIST_DIR/DBSutra.iconset"
    mkdir -p "$ICONSET"
    for sz in 16 32 64 128 256 512; do
        sips -z "$sz" "$sz" "$ROOT_DIR/packaging/assets/dbsutra-1024.png" --out "$ICONSET/icon_${sz}x${sz}.png" >/dev/null
        sz2=$((sz * 2))
        sips -z "$sz2" "$sz2" "$ROOT_DIR/packaging/assets/dbsutra-1024.png" --out "$ICONSET/icon_${sz}x${sz}@2x.png" >/dev/null
    done
    iconutil -c icns "$ICONSET" -o "$APP_BUNDLE/Contents/Resources/DBSutra.icns"
    rm -rf "$ICONSET"
fi

echo "==> Ad-hoc / Developer ID codesigning DBSutra.app..."
SIGN_ID="${APPLE_SIGNING_IDENTITY:--}"
codesign --force --deep --options runtime \
    --entitlements "$ROOT_DIR/packaging/macos/entitlements.plist" \
    --sign "$SIGN_ID" "$APP_BUNDLE"

echo "==> Creating DMG drag-and-drop installer..."
DMG_STAGE="$DIST_DIR/dmg-stage"
rm -rf "$DMG_STAGE"
mkdir -p "$DMG_STAGE"
ditto "$APP_BUNDLE" "$DMG_STAGE/DBSutra.app"
ln -s /Applications "$DMG_STAGE/Applications"
hdiutil create -volname "DBSutra $VERSION" \
    -srcfolder "$DMG_STAGE" \
    -ov -format UDZO \
    "$DIST_DIR/DBSutra-${VERSION}-universal.dmg"
rm -rf "$DMG_STAGE"

echo "==> Creating native macOS .pkg installer..."
PKG_VERSION="${VERSION%%-*}"
pkgbuild --component "$APP_BUNDLE" \
    --install-location "/Applications" \
    --identifier "dev.dbsutra.DBSutra" \
    --version "$PKG_VERSION" \
    "$DIST_DIR/DBSutra-${VERSION}-universal.pkg"

echo "Done! Outputs in $DIST_DIR"
