#!/bin/zsh
# Build a synth or an effect and package it as an Audio Unit.
#   scripts/bundle.sh monor82             build into target/bundle/<Name>.component (ad-hoc signed)
#   scripts/bundle.sh monor82 --install   and copy it to ~/Library/Audio/Plug-Ins/Components
#   scripts/bundle.sh monor82 --uninstall
#   scripts/bundle.sh monor82 --built    package what check.sh has compiled
# Installing refuses while Logic Pro or MainStage runs (OK_HOST_OPEN=1 overrides). Every install raises the version's
# last number, which makes the hosts validate the plug-in again, and takes the place of the same plug-in under an earlier name.
# That number starts at 100, and again after --uninstall: a release's is lower, and hosts tell two builds apart by their versions only.
set -euo pipefail
cd "${0:A:h}/.."
source scripts/bundles.sh; named "$1"
DEST="$HOME/Library/Audio/Plug-Ins/Components/$NAME.component"
# where this plug-in is installed: hosts know it by these codes, so it may also be there under a name it had before
codes() { /usr/libexec/PlistBuddy -c "Print :AudioComponents:0:manufacturer" -c "Print :AudioComponents:0:type" -c "Print :AudioComponents:0:subtype" "$1/Contents/Info.plist" 2>/dev/null; }
installed=()
for c in "${DEST:h}"/*.component(N); do [[ $(codes "$c") != "Dpvy"$'\n'"$TYPE"$'\n'"$SUBTYPE" ]] || installed+=("$c"); done
host_open() { [[ "${OK_HOST_OPEN:-}" != 1 ]] && { pgrep -x "Logic Pro" || pgrep -x MainStage; } >/dev/null; }
refresh() { killall -9 AudioComponentRegistrar 2>/dev/null || true; }

if [[ "${2:-}" == --uninstall ]]; then
  host_open && { echo "Close Logic Pro and MainStage first." >&2; exit 2; }
  (( $#installed )) || { echo "$NAME is not installed"; exit 0; }
  rm -rf $installed; refresh; print -l "removed "$^installed; exit 0
fi

source scripts/kache.sh
[[ "${2:-}" == --built ]] || cargo build --release -j ${SYNTH_CORES:-6} -p "$CRATE" --features plugin   # check.sh compiles them all at once
v=$(version)
maj=${v%%.*}; min=${${v#*.}%%.*}; patch=${v##*.}
(( patch < 100 )) && patch=100
B="target/bundle/$NAME.component"
for c in $installed; do
  old=$(/usr/libexec/PlistBuddy -c "Print :AudioComponents:0:version" "$c/Contents/Info.plist")
  (( (old >> 8) == ((maj << 8) | min) && (old & 0xFF) >= patch )) && patch=$(( (old & 0xFF) + 1 ))
done
(( patch < 256 )) || { echo "$NAME has no version numbers left: run this with --uninstall, then install it again" >&2; exit 1; }

bundle component "target/release/lib$CRATE.dylib" target/bundle $maj.$min.$patch
codesign --force --sign - --timestamp=none "$B" 2>/dev/null
codesign --verify --strict "$B"
echo "bundled $B $maj.$min.$patch"
[[ "${2:-}" == --install ]] || exit 0
host_open && { echo "Close Logic Pro and MainStage first." >&2; exit 2; }
mkdir -p "${DEST:h}"   # a Mac that never had a plug-in has no such folder
for c in "$DEST" $installed; do
  [[ $c == $DEST ]] || echo "removing $c, its earlier name"
  rm -rf "$c"
done
cp -R "$B" "$DEST"; refresh
echo "installed $DEST"
theirs="/Library/Audio/Plug-Ins/Components/$NAME.component"
[[ ! -d $theirs ]] || echo "WARNING: the installer's copy is there too, $theirs. With two versions on a Mac, MainStage may not list the synth, and a host may open either: remove one." >&2
