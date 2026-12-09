#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
VER="4.0.1"
PKG="git-hub-desktop-lite"
STAGE="target/deb-stage"
OUT="target/${PKG}_${VER}_amd64.deb"

rm -rf "$STAGE"
mkdir -p "$STAGE/DEBIAN" \
  "$STAGE/usr/bin" \
  "$STAGE/usr/share/applications" \
  "$STAGE/usr/share/icons/hicolor/32x32/apps" \
  "$STAGE/usr/share/icons/hicolor/128x128/apps" \
  "$STAGE/usr/share/icons/hicolor/256x256/apps" \
  "$STAGE/usr/share/icons/hicolor/512x512/apps"

cp target/release/github-desktop-lite "$STAGE/usr/bin/github-desktop-lite"
chmod 755 "$STAGE/usr/bin/github-desktop-lite"

for sz in 32x32 128x128 256x256 512x512; do
  cp "../app/static/linux/logos/${sz}.png" "$STAGE/usr/share/icons/hicolor/${sz}/apps/github-desktop-lite.png"
done

cat > "$STAGE/usr/share/applications/github-desktop-lite.desktop" <<'DESK'
[Desktop Entry]
Name=GitHub Desktop Lite
Comment=Fast native GTK4 Git & GitHub client
Exec=github-desktop-lite %U
Icon=github-desktop-lite
Terminal=false
Type=Application
Categories=Development;RevisionControl;
StartupWMClass=io.github.shiftkey.DesktopLite
DESK

SIZE_KB=$(du -sk "$STAGE/usr" | awk '{print $1}')
cat > "$STAGE/DEBIAN/control" <<CTL
Package: ${PKG}
Version: ${VER}
Architecture: amd64
Maintainer: ubuntu
Installed-Size: ${SIZE_KB}
Section: devel
Priority: optional
Depends: git, libgtk-4-1, libadwaita-1-0, libsecret-1-0
Recommends: git-lfs
Description: GitHub Desktop Lite (native GTK4 + Rust)
 Fast, low-memory Git & GitHub client built with GTK4 and Rust.
CTL

dpkg-deb --build --root-owner-group "$STAGE" "$OUT"
ls -lh "$OUT"
