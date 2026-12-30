#!/bin/zsh
# Builds the Mac installer: every synth and effect as an Audio Unit and a VST3, and the app, for Apple silicon and Intel. Installs nothing.
# FOLDER/out/CLAP gets each one as a CLAP too: for the checks only, not in the installer.
#   scripts/release/mac.sh [FOLDER]           default target/release-mac; needs about 6 GB there. FOLDER/out gets the installer.
# It is signed if this Mac's keychain has Apple's Developer ID certificates, and notarised if it also has the notary profile
# (`xcrun notarytool store-credentials vintage-synths`). Otherwise it says what is missing and makes an unsigned one, which macOS blocks until its user
# allows it: for testing.
#   SYNTH_TOOLS     from release/tools.sh, for the licence check
#   SIGN=no         leaves signing out; SIGN=must stops if anything for it is missing
#   NOTARY_PROFILE  another name for the profile
# Then check what it made: scripts/release/check-mac.sh FOLDER/out
set -euo pipefail
cd "${0:A:h}/../.."
source scripts/bundles.sh
D=${1:-target/release-mac}; mkdir -p "$D"; D=${D:A} OUT="${D:A}/out" J=${JOBS:-6}
ID=dev.dpvy.vintage-synths NOTARY_PROFILE=${NOTARY_PROFILE:-vintage-synths}
SECONDS=0; step() { printf '%-70s %4d s\n' "$1" $SECONDS; }
v=$(version); plugins=(plugins/*/bundle.env(:h:t))
[[ $v == <->.<->.<-> ]] || { echo "FAIL Cargo.toml's version $v is not three numbers" >&2; exit 1; }

# what there is to sign with
app_id="" pkg_id="" notary=0 missing=()
if [[ "${SIGN:-}" != no ]]; then
  found=$(security find-identity -v 2>/dev/null)
  app_id=$(sed -n 's/.*"\(Developer ID Application: .*\)"$/\1/p' <<< "$found" | head -1)
  pkg_id=$(sed -n 's/.*"\(Developer ID Installer: .*\)"$/\1/p' <<< "$found" | head -1)
  [[ -n $app_id ]] || missing+="the Developer ID Application certificate"
  [[ -n $pkg_id ]] || missing+="the Developer ID Installer certificate"
  xcrun notarytool history --keychain-profile "$NOTARY_PROFILE" >/dev/null 2>&1 && notary=1 || missing+="the notary profile $NOTARY_PROFILE"
  [[ "${SIGN:-}" != must || $#missing == 0 ]] || { echo "FAIL missing from the keychain: ${(j:, :)missing}" >&2; exit 1; }
fi
# half a signature helps nobody
[[ -n $app_id && -n $pkg_id ]] || app_id="" pkg_id="" notary=0
sign() {
  if [[ -n $app_id ]]; then codesign --force --options runtime --timestamp --sign "$app_id" "$1"
  else codesign --force --options runtime --timestamp=none --sign - "$1" 2>/dev/null; fi
  codesign --verify --strict "$1"
}

if [[ -n "${SYNTH_TOOLS:-}" ]]; then scripts/release/licences.sh --check
elif [[ "${SIGN:-}" == must ]]; then echo "FAIL the licence check needs SYNTH_TOOLS" >&2; exit 1
else echo "skip the licence check: SYNTH_TOOLS is not set"; fi

# the builder's own folders stay out of the files; the compilers' flags are split at spaces
[[ "$HOME$D$PWD" != *' '* ]] || { echo "FAIL the folders for this can't have a space in their names: $HOME, $D, $PWD" >&2; exit 1; }
export MACOSX_DEPLOYMENT_TARGET=11.0 RUSTFLAGS="--remap-path-prefix=$HOME=/build --remap-path-prefix=$D=/build/target --remap-path-prefix=$PWD=/build/synths"
export CXXFLAGS="-DCLAP_WRAPPER_LOGLEVEL=0 -ffile-prefix-map=$HOME=/build -ffile-prefix-map=$PWD=/build/synths" CFLAGS="-ffile-prefix-map=$HOME=/build"
unset RUSTC_WRAPPER
arches=(aarch64-apple-darwin x86_64-apple-darwin)
for a in $arches; do
  # the app is built by itself: it can't hold synths that have a plug-in's entry points
  CARGO_TARGET_DIR="$D/plugins" cargo build --release --locked -j $J -p${^plugins} --features ${(j:,:)${plugins/%//plugin}} --target $a
  CARGO_TARGET_DIR="$D/app" cargo build --release --locked -j $J -p synth-app --target $a
  step "ok   built for $a"
done

rm -rf "${OUT:?}"; mkdir -p "$OUT"/{Components,VST3,CLAP,App,parts,lib,resources}
both() { lipo -create "$D/$1/aarch64-apple-darwin/release/$2" "$D/$1/x86_64-apple-darwin/release/$2" -output "$3"; }
typeset -A dir=(component Components vst3 VST3) note=(vst3 "VST is a registered trademark of Steinberg Media Technologies GmbH.")
typeset -A said=(component "Audio Unit, for Logic, MainStage and GarageBand" vst3 "VST® 3, for most other music software")
finish() { plutil -replace LSMinimumSystemVersion -string 11.0 "$1/Contents/Info.plist"; sign "$1"; }
for p in $plugins; do
  named $p
  both plugins lib$CRATE.dylib "$OUT/lib/$CRATE"
  # its name for itself is otherwise where cargo put it
  install_name_tool -id "@rpath/$NAME" "$OUT/lib/$CRATE" 2>/dev/null
  for f in component vst3; do bundle $f "$OUT/lib/$CRATE" "$OUT/$dir[$f]" $v; finish "$OUT/$dir[$f]/$NAME.$f"; done
  bundle clap "$OUT/lib/$CRATE" "$OUT/CLAP" $v; codesign --force --sign - --timestamp=none "$OUT/CLAP/$NAME.clap" 2>/dev/null || { echo "FAIL signing $NAME.clap" >&2; exit 1; }
done
APP="$OUT/App/Vintage Synths.app"
both app synth-app "$OUT/lib/app"
app_bundle "$OUT/lib/app" "$APP" $v; finish "$APP"
step "ok   $#plugins plug-ins in two formats, and the app"

# One part for each plug-in and format. A part that may be "relocated" would follow a copy the user has elsewhere, and one with a
# checked version would leave a newer copy alone, so that going back a version did nothing.
WORK=$(mktemp -d "$D/work.XXXX"); trap 'rm -rf "${WORK:?}"' EXIT
part() {  # BUNDLE IDENTIFIER PLACE
  local w="$WORK/$2"
  mkdir -p "$w/root"; cp -R "$1" "$w/root/"
  pkgbuild --analyze --root "$w/root" "$w/c.plist" >/dev/null
  plutil -replace 0.BundleIsRelocatable -bool NO "$w/c.plist"
  plutil -replace 0.BundleIsVersionChecked -bool NO "$w/c.plist"
  pkgbuild --quiet --root "$w/root" --component-plist "$w/c.plist" --identifier "$ID.$2" --version $v --min-os-version 11.0 --compression latest \
    --install-location "$3" "$OUT/parts/$2.pkg"
}
choices="" ids=()
ref() { choices+="<pkg-ref id=\"$ID.$1\" version=\"$v\">$1.pkg</pkg-ref>"; }
part "$APP" app "/Applications/Vintage Synths" & ids+=$!
choices+="<choice id=\"app\" title=\"Vintage Synths, the app\" description=\"Plays the synths without other music software.\"><pkg-ref id=\"$ID.app\"/></choice>"; ref app
typeset -A group=(synth "" effect "")
for p in $plugins; do
  named $p
  about=$(sed -n 's/^description = "\(.*\)"/\1/p' plugins/$p/Cargo.toml | sed 's/&/\&amp;/g; s/</\&lt;/g; s/"/\&quot;/g')
  inner=""
  for f in component vst3; do
    (( $#ids < J )) || { wait $ids[1]; shift ids; }
    part "$OUT/$dir[$f]/$NAME.$f" $CRATE.$f "/Library/Audio/Plug-Ins/$dir[$f]" & ids+=$!
    choices+="<choice id=\"$CRATE.$f\" title=\"$said[$f]\" description=\"${note[$f]:-}\"><pkg-ref id=\"$ID.$CRATE.$f\"/></choice>"; ref $CRATE.$f
    inner+="<line choice=\"$CRATE.$f\"/>"
  done
  choices+="<choice id=\"$CRATE\" title=\"$NAME\" description=\"$about\"/>"
  [[ "${KIND:-synth}" == synth ]] && g=synth || g=effect
  group[$g]+="<line choice=\"$CRATE\">$inner</line>"
done
for i in $ids; do wait $i; done
# always installed, and last
mkdir -p "$WORK/common" "$WORK/scripts"
cp scripts/release/mac/Uninstall.command "$WORK/common/"; { cat LICENSE; printf '\n\n'; cat THIRD-PARTY.txt; } > "$WORK/common/Licences.txt"
cp scripts/release/mac/postinstall "$WORK/scripts/"
pkgbuild --quiet --root "$WORK/common" --scripts "$WORK/scripts" --identifier $ID.common --version $v --min-os-version 11.0 --compression latest \
  --install-location "/Applications/Vintage Synths" "$OUT/parts/common.pkg"
ref common
choices+="<choice id=\"synths\" title=\"Synths\"/><choice id=\"effects\" title=\"Effects and vocoder\"/>"
choices+="<choice id=\"common\" title=\"Licences and uninstaller\" enabled=\"false\"><pkg-ref id=\"$ID.common\"/></choice>"
cp LICENSE "$OUT/resources/LICENSE.txt"
# the picture goes into the page itself: productbuild leaves out any file that its script doesn't name
logo=""; [[ ! -f scripts/release/mac/logo.png ]] || logo="<img src=\"data:image/png;base64,$(base64 -i scripts/release/mac/logo.png | tr -d '\n')\" width=\"96\" alt=\"\">"
sed "s/NUMBER/$v/; s|<p>LOGO</p>|${logo:+<p>$logo</p>}|" scripts/release/mac/welcome.html > "$OUT/resources/welcome.html"
cat > "$WORK/dist.xml" <<X
<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
<title>Vintage Synths $v</title>
<welcome file="welcome.html" mime-type="text/html"/>
<license file="LICENSE.txt"/>
<options customize="always" require-scripts="false" hostArchitectures="arm64,x86_64"/>
<domains enable_anywhere="false" enable_currentUserHome="true" enable_localSystem="true"/>
<volume-check><allowed-os-versions><os-version min="11.0"/></allowed-os-versions></volume-check>
<choices-outline><line choice="app"/><line choice="synths">$group[synth]</line><line choice="effects">$group[effect]</line><line choice="common"/></choices-outline>
$choices
</installer-gui-script>
X
xmllint --noout "$WORK/dist.xml"
PKG="$OUT/vintage-synths-$v-mac.pkg"; (( notary )) || PKG="${PKG%.pkg}-$([[ -n $pkg_id ]] && echo not-notarised || echo unsigned).pkg"
with=(); [[ -z $pkg_id ]] || with=(--sign "$pkg_id" --timestamp)
productbuild --quiet --distribution "$WORK/dist.xml" --resources "$OUT/resources" --package-path "$OUT/parts" $with "$PKG"
step "ok   ${PKG:t}, $(du -m "$PKG" | cut -f1) MB"
if (( notary )); then
  xcrun notarytool submit "$PKG" --keychain-profile "$NOTARY_PROFILE" --wait --output-format json > "$WORK/notary.json" || true
  answer=$(plutil -extract status raw "$WORK/notary.json" 2>/dev/null || true)
  if [[ $answer != Accepted ]]; then
    echo "FAIL Apple's notary said: ${answer:-nothing}" >&2
    xcrun notarytool log "$(plutil -extract id raw "$WORK/notary.json")" --keychain-profile "$NOTARY_PROFILE" >&2 || true
    exit 1
  fi
  xcrun stapler staple -q "$PKG"; step "ok   notarised"
fi
if [[ -z $pkg_id ]]; then echo "UNSIGNED, for testing: macOS blocks it on other Macs until their user allows it. ${missing:+Missing from the keychain: ${(j:, :)missing}.}"
elif (( ! notary )); then echo "SIGNED BUT NOT NOTARISED, for testing only. Missing from the keychain: ${(j:, :)missing}."
else echo "Signed as $app_id, and notarised."; fi
(cd "$OUT" && shasum -a 256 "${PKG:t}" > "${PKG:t}.sha256")
echo "made $PKG"
