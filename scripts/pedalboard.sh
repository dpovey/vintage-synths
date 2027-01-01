#!/bin/zsh
# Build the pedalboard as a Mac application to double-click: target/Vintage Pedalboard.app (ad-hoc signed, for this Mac's processor).
# It hears a guitar, which macOS counts as the microphone: the bundle says why it asks, and the signature carries the entitlement for it.
set -euo pipefail
cd "${0:A:h}/.."
source scripts/kache.sh; source scripts/bundles.sh
cargo build --release -j ${SYNTH_CORES:-6} -p synth-pedalboard
A="target/Vintage Pedalboard.app"
app_bundle target/release/synth-pedalboard "$A" $(version) pedalboard "To hear the guitar that is plugged into your audio interface."
codesign --force --options runtime --entitlements pedalboard/entitlements.plist --sign - --timestamp=none "$A" 2>/dev/null
codesign --verify --strict "$A"
echo "built $PWD/$A"
