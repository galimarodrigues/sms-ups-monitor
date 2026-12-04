#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --release --locked
TARGET_DIR="${CARGO_TARGET_DIR:-target}"
APP="$(pwd)/build/Monitor do Nobreak.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" build/MonitorIcon.iconset
cp mac/Info.plist "$APP/Contents/Info.plist"
cp "$TARGET_DIR/release/sms-ups-monitor" "$APP/Contents/MacOS/sms-ups-monitor"
swiftc -swift-version 5 mac/App.swift -o "$APP/Contents/MacOS/MonitorNobreak" -framework AppKit -framework WebKit
for spec in '16 icon_16x16.png' '32 icon_16x16@2x.png' '32 icon_32x32.png' '64 icon_32x32@2x.png' '128 icon_128x128.png' '256 icon_128x128@2x.png' '256 icon_256x256.png' '512 icon_256x256@2x.png' '512 icon_512x512.png' '1024 icon_512x512@2x.png'; do
    set -- $spec
    sips -z "$1" "$1" mac/icone.png --out "build/MonitorIcon.iconset/$2" >/dev/null
done
iconutil -c icns build/MonitorIcon.iconset -o "$APP/Contents/Resources/MonitorIcon.icns"
printf 'Aplicativo criado em %s\n' "$APP"
