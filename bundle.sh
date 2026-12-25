#!/bin/sh
# Builds target/gpui-sim.app
set -e
cd "$(dirname "$0")"
cargo build --release
app="target/gpui-sim.app/Contents"
mkdir -p "$app/MacOS"
cp target/release/gpui-sim "$app/MacOS/gpui-sim"
cat > "$app/Info.plist" <<'P'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>dev.local.gpui-sim</string>
<key>CFBundleName</key><string>gpui-sim</string>
<key>CFBundleExecutable</key><string>gpui-sim</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
P
codesign -s - --force target/gpui-sim.app
