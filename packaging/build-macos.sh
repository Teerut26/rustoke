#!/usr/bin/env bash
# Wrap target/release/rustoke in Rustoke.app and a drag-to-Applications .dmg.
# Usage: cargo build --release && ./packaging/build-macos.sh <arm64|x64>
set -euo pipefail
cd "$(dirname "$0")/.."
. packaging/version.sh
ARCH=${1:?usage: build-macos.sh <arm64|x64>}

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
APP="$WORK/dmg/Rustoke.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$WORK/rustoke.iconset" dist
cp target/release/rustoke "$APP/Contents/MacOS/rustoke"
sed "s/@VERSION@/$VERSION/g" packaging/Info.plist > "$APP/Contents/Info.plist"

for size in 16 32 128 256 512; do
  sips -z $size $size assets/icon.png --out "$WORK/rustoke.iconset/icon_${size}x${size}.png" >/dev/null
  sips -z $((size * 2)) $((size * 2)) assets/icon.png --out "$WORK/rustoke.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$WORK/rustoke.iconset" -o "$APP/Contents/Resources/rustoke.icns"

# Ad-hoc signature: without it a downloaded app is reported as damaged on Apple Silicon.
codesign --force --deep --sign - "$APP"
codesign --verify --deep --strict "$APP"

ln -s /Applications "$WORK/dmg/Applications"
hdiutil create -volname Rustoke -srcfolder "$WORK/dmg" -ov -format UDZO \
  "dist/rustoke-$VERSION-macos-$ARCH.dmg"
