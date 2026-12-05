#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
DIST_DIR="$ROOT_DIR/dist/linux"
APPDIR="$DIST_DIR/DBSutra.AppDir"
ARCH="${APPIMAGE_ARCH:-$(uname -m)}"
VERSION="${DBSUTRA_VERSION:-0.1.0}"
BIN_PATH="${DBSUTRA_BIN_PATH:-$ROOT_DIR/target/release/dbsutra}"

if [[ ! -x "$BIN_PATH" ]]; then
    cargo build --release -p dbsutra-app
    BIN_PATH="$ROOT_DIR/target/release/dbsutra"
fi

rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/scalable/apps"

cp "$BIN_PATH" "$APPDIR/usr/bin/dbsutra"
chmod +x "$APPDIR/usr/bin/dbsutra"
cp "$ROOT_DIR/packaging/linux/dev.dbsutra.DBSutra.desktop" "$APPDIR/dev.dbsutra.DBSutra.desktop"
cp "$ROOT_DIR/packaging/linux/dev.dbsutra.DBSutra.desktop" "$APPDIR/usr/share/applications/dev.dbsutra.DBSutra.desktop"
cp "$ROOT_DIR/packaging/assets/dbsutra.svg" "$APPDIR/dev.dbsutra.DBSutra.svg"
cp "$ROOT_DIR/packaging/assets/dbsutra.svg" "$APPDIR/usr/share/icons/hicolor/scalable/apps/dev.dbsutra.DBSutra.svg"
ln -sf dev.dbsutra.DBSutra.svg "$APPDIR/.DirIcon"

cat > "$APPDIR/AppRun" <<'EOF'
#!/usr/bin/env sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/dbsutra" "$@"
EOF
chmod +x "$APPDIR/AppRun"

if command -v appimagetool >/dev/null 2>&1; then
    APPIMAGE_EXTRACT_AND_RUN=1 ARCH="$ARCH" appimagetool "$APPDIR" "$DIST_DIR/DBSutra-${VERSION}-${ARCH}.AppImage"
else
    echo "AppDir staged at $APPDIR (install appimagetool to produce .AppImage)"
fi
