#!/usr/bin/env bash
# Assembles ferroshot.app and a dmg in dist/macos/ from the release binaries. Run it on a Mac.
set -euo pipefail
cd "$(dirname "$0")/../.."

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
out=dist/macos
app=$out/ferroshot.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/ferroshot "$out/"
cp target/release/ferroshot-gui "$app/Contents/MacOS/"
# CFBundleVersion must be plain MAJOR.MINOR.PATCH.
sed "s/@VERSION@/${version%%[-+]*}/g" assets/macos/Info.plist >"$app/Contents/Info.plist"

iconset=$(mktemp -d)/icon.iconset
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" assets/icon.png --out "$iconset/icon_${size}x${size}.png"
    sips -z $((size * 2)) $((size * 2)) assets/icon.png --out "$iconset/icon_${size}x${size}@2x.png"
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/icon.icns"

stage=$(mktemp -d)
cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
hdiutil create -volname ferroshot -srcfolder "$stage" -ov -format UDZO "$out/ferroshot-$version-macos.dmg"
