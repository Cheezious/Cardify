#!/bin/bash
# Builds "Card Player.app" next to this script (macOS only)
set -e
cd "$(dirname "$0")"
cargo build --release
APP="Card Player.app"
mkdir -p "$APP/Contents/MacOS"
cp target/release/card-player "$APP/Contents/MacOS/card-player"
cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Card Player</string>
  <key>CFBundleIdentifier</key><string>local.cardplayer</string>
  <key>CFBundleExecutable</key><string>card-player</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSRemovableVolumesUsageDescription</key><string>Card Player reads the music on your card.</string>
</dict></plist>
PLIST
# use icon.png, if there is one, as the app's picture
if [ -f icon.png ]; then
  mkdir -p "$APP/Contents/Resources"
  sips -z 512 512 -s format icns icon.png --out "$APP/Contents/Resources/icon.icns"
  plutil -replace CFBundleIconFile -string icon "$APP/Contents/Info.plist"
  touch "$APP"
fi
codesign --force --sign - "$APP"
echo "Done. Drag '$APP' into Applications."
