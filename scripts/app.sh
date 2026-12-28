#!/bin/zsh
# Build the app that plays the synths without a DAW, as a Mac application to double-click: target/Vintage Synths.app
# (ad-hoc signed, for this Mac's processor).
set -euo pipefail
cd "${0:A:h}/.."
source scripts/kache.sh
cargo build --release -j 6 -p synth-app
v=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)
A="target/Vintage Synths.app"
rm -rf "$A"; mkdir -p "$A/Contents/MacOS"
cp target/release/synth-app "$A/Contents/MacOS/Vintage Synths"
cat > "$A/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>Vintage Synths</string>
  <key>CFBundleIdentifier</key><string>dev.dpvy.vintage-synths</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleName</key><string>Vintage Synths</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$v</string>
  <key>CFBundleVersion</key><string>$v</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.music</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
P
plutil -lint "$A/Contents/Info.plist" >/dev/null
codesign --force --sign - --timestamp=none "$A" 2>/dev/null
codesign --verify --strict "$A"
echo "built $PWD/$A"
