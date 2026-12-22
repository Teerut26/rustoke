#!/usr/bin/env bash
# Package target/release/rustoke as .deb and .AppImage (x86_64).
# Needs cargo-deb and curl. Usage: cargo build --release && ./packaging/build-linux.sh
set -euo pipefail
cd "$(dirname "$0")/.."
. packaging/version.sh
mkdir -p dist

cargo deb --no-build --deb-version "$VERSION" --output "dist/rustoke-$VERSION-linux-x64.deb"

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
curl -fsSL --retry 3 -o "$WORK/linuxdeploy" \
  https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-x86_64.AppImage
chmod +x "$WORK/linuxdeploy"

# The window system loads xkbcommon at runtime, so linuxdeploy cannot discover it by itself.
libs=()
for name in libxkbcommon.so.0 libxkbcommon-x11.so.0; do
  path=$(ldconfig -p | awk -v n="$name" '$1 == n && /x86-64/ { print $NF; exit }')
  [ -n "$path" ] || { echo "missing $name" >&2; exit 1; }
  libs+=(--library "$path")
done

export APPIMAGE_EXTRACT_AND_RUN=1 # CI runners have no FUSE
export LDAI_OUTPUT="dist/rustoke-$VERSION-linux-x64.AppImage"
"$WORK/linuxdeploy" --appdir "$WORK/AppDir" \
  --executable target/release/rustoke \
  --desktop-file packaging/rustoke.desktop \
  --icon-file assets/icon-256.png --icon-filename rustoke \
  "${libs[@]}" \
  --output appimage
