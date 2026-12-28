#!/bin/zsh
# Build a synth or an effect and package it as an Audio Unit.
#   scripts/bundle.sh mono82             build into target/bundle/<Name>.component (ad-hoc signed)
#   scripts/bundle.sh mono82 --install   and copy it to ~/Library/Audio/Plug-Ins/Components
#   scripts/bundle.sh mono82 --uninstall
#   scripts/bundle.sh mono82 --built    package what check.sh has compiled
# Installing refuses while Logic Pro or MainStage runs (OK_HOST_OPEN=1 overrides). Every install raises the version's
# last number, which makes the hosts validate the plug-in again.
set -euo pipefail
cd "${0:A:h}/.."
source scripts/bundles.sh; named "$1"
DEST="$HOME/Library/Audio/Plug-Ins/Components/$NAME.component"
host_open() { [[ "${OK_HOST_OPEN:-}" != 1 ]] && { pgrep -x "Logic Pro" || pgrep -x MainStage; } >/dev/null; }
refresh() { killall -9 AudioComponentRegistrar 2>/dev/null || true; }

if [[ "${2:-}" == --uninstall ]]; then
  host_open && { echo "Close Logic Pro and MainStage first." >&2; exit 2; }
  rm -rf "$DEST"; refresh; echo "removed $DEST"; exit 0
fi

source scripts/kache.sh
[[ "${2:-}" == --built ]] || cargo build --release -j 6 -p "$CRATE" --features plugin   # check.sh compiles them all at once
v=$(version)
maj=${v%%.*}; min=${${v#*.}%%.*}; patch=${v##*.}
if [[ -f "$DEST/Contents/Info.plist" ]]; then
  old=$(/usr/libexec/PlistBuddy -c "Print :AudioComponents:0:version" "$DEST/Contents/Info.plist")
  (( (old >> 8) == ((maj << 8) | min) )) && patch=$(( (old & 0xFF) + 1 ))
fi
(( patch < 256 )) || { echo "raise the minor version in Cargo.toml" >&2; exit 1; }

B="target/bundle/$NAME.component"
bundle component "target/release/lib$CRATE.dylib" target/bundle $maj.$min.$patch
codesign --force --sign - --timestamp=none "$B" 2>/dev/null
codesign --verify --strict "$B"
echo "bundled $B $maj.$min.$patch"
[[ "${2:-}" == --install ]] || exit 0
host_open && { echo "Close Logic Pro and MainStage first." >&2; exit 2; }
rm -rf "$DEST"; mkdir -p "${DEST:h}"   # a Mac that never had a plug-in has no such folder
cp -R "$B" "$DEST"; refresh
echo "installed $DEST"
