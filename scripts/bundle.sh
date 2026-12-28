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
source "plugins/$1/bundle.env"
# SECOND: the bundle holds a second Audio Unit, an ordinary effect for an audio track
# a vocoder is an effect that hears the keys
case "${KIND:-synth}" in
  effect) TYPE=aufx WHAT=effect TAG=Effects ;;
  vocoder) TYPE=aumf WHAT=vocoder TAG=Effects ;;
  *) TYPE=aumu WHAT=synthesizer TAG=Synthesizer ;;
esac
DEST="$HOME/Library/Audio/Plug-Ins/Components/$NAME.component"
host_open() { [[ "${OK_HOST_OPEN:-}" != 1 ]] && { pgrep -x "Logic Pro" || pgrep -x MainStage; } >/dev/null; }
refresh() { killall -9 AudioComponentRegistrar 2>/dev/null || true; }

if [[ "${2:-}" == --uninstall ]]; then
  host_open && { echo "Close Logic Pro and MainStage first." >&2; exit 2; }
  rm -rf "$DEST"; refresh; echo "removed $DEST"; exit 0
fi

source scripts/kache.sh
[[ "${2:-}" == --built ]] || cargo build --release -j 6 -p "$CRATE" --features plugin   # check.sh compiles them all at once
v=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)
maj=${v%%.*}; min=${${v#*.}%%.*}; patch=${v##*.}
if [[ -f "$DEST/Contents/Info.plist" ]]; then
  old=$(/usr/libexec/PlistBuddy -c "Print :AudioComponents:0:version" "$DEST/Contents/Info.plist")
  (( (old >> 8) == ((maj << 8) | min) )) && patch=$(( (old & 0xFF) + 1 ))
fi
(( patch < 256 )) || { echo "raise the minor version in Cargo.toml" >&2; exit 1; }

B="target/bundle/$NAME.component"
rm -rf "$B"; mkdir -p "$B/Contents/MacOS"
cp "target/release/lib$CRATE.dylib" "$B/Contents/MacOS/$NAME"
sed -e "s/@NAME@/$NAME/g; s/@CRATE@/$CRATE/g; s/@SUBTYPE@/$SUBTYPE/g; s/@TYPE@/$TYPE/g; s/@WHAT@/$WHAT/g; s/@TAG@/$TAG/g; s/@VERSION@/$maj.$min.$patch/g" \
    -e "s/@AU_VERSION@/$(( maj << 16 | min << 8 | patch ))/g" scripts/Info.plist.in > "$B/Contents/Info.plist"
if [[ -n "${SECOND:-}" ]]; then
  p() { /usr/libexec/PlistBuddy -c "$1" "$B/Contents/Info.plist"; }
  p "Copy :AudioComponents:0 :AudioComponents:1"
  p "Set :AudioComponents:1:type aufx"; p "Set :AudioComponents:1:subtype $SECOND_SUBTYPE"
  p "Set :AudioComponents:1:name Dpvy: $NAME $SECOND"; p "Set :AudioComponents:1:description $NAME $SECOND ${WHAT/synthesizer/effect}"
  p "Set :AudioComponents:1:tags:0 Effects"
  p "Set :AudioComponents:1:factoryFunction GetPluginFactoryAUV2_1"
fi
printf 'BNDL????' > "$B/Contents/PkgInfo"
plutil -lint "$B/Contents/Info.plist" >/dev/null
codesign --force --sign - --timestamp=none "$B" 2>/dev/null
codesign --verify --strict "$B"
echo "bundled $B $maj.$min.$patch"
[[ "${2:-}" == --install ]] || exit 0
host_open && { echo "Close Logic Pro and MainStage first." >&2; exit 2; }
rm -rf "$DEST"; mkdir -p "${DEST:h}"   # a Mac that never had a plug-in has no such folder
cp -R "$B" "$DEST"; refresh
echo "installed $DEST"
