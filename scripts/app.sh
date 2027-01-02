#!/bin/zsh
# Build the app that plays the synths without a DAW, as a Mac application to double-click: target/Vintage Synths.app
# (ad-hoc signed, for this Mac's processor).
set -euo pipefail
cd "${0:A:h}/.."
source scripts/kache.sh; source scripts/bundles.sh
cargo build --release -j ${SYNTH_CORES:-6} -p synth-app
v=$(version)
A="target/Vintage Synths.app"
app_bundle target/release/synth-app "$A" $v app "For the voice that you play through a vocoder."
codesign --force --options runtime --entitlements app/entitlements.plist --sign - --timestamp=none "$A" 2>/dev/null
codesign --verify --strict "$A"
echo "built $PWD/$A"
