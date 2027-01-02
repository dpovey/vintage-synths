#!/bin/zsh
# Builds the two Mac installers, for Apple silicon and for Intel: every synth and effect as an Audio Unit and a VST3, the app and the pedalboard. Installs nothing.
# Nearly all of a plug-in is code that all of them share, so an installer holds one archive of everything, compressed together. mac/postinstall
# unpacks what was ticked.
#   scripts/release/mac.sh [FOLDER]           default target/release-mac; needs about 6 GB there. FOLDER/out/arm64 and FOLDER/out/x86_64 get an
#                                             installer each, and what is in it. CLAP there is for the checks only.
# It is signed if this Mac's keychain has Apple's Developer ID certificates, and notarised if it also has the notary profile
# (`xcrun notarytool store-credentials vintage-synths`). Otherwise it says what is missing and makes an unsigned one, which macOS blocks until its user
# allows it: for testing.
#   SYNTH_TOOLS     from release/tools.sh, for the licence check
#   SIGN=no         leaves signing out; SIGN=must stops if anything for it is missing
#   NOTARY_PROFILE  another name for the profile
#   ARCHES          arm64 or x86_64, for one of the two only
#   BOARD=no        leaves the pedalboard out; what else has to change then is in notes/releasing.md
# Then check what it made: scripts/release/check-mac.sh FOLDER/out/arm64, and the same for x86_64
set -euo pipefail
cd "${0:A:h}/../.."
source scripts/bundles.sh; source scripts/ended.sh
D=${1:-target/release-mac}; mkdir -p "$D"; D=${D:A} OUT="${D:A}/out" J=${JOBS:-6}
ID=dev.dpvy.vintage-synths NOTARY_PROFILE=${NOTARY_PROFILE:-vintage-synths}
SECONDS=0; step() { printf '%-70s %4d s\n' "$1" $SECONDS; }
v=$(version); plugins=(plugins/*/bundle.env(:h:t))
case "${BOARD:-yes}" in
  yes) board=1 apps="the app and the pedalboard" ;;
  no) board=0 apps="the app, without the pedalboard" ;;
  *) echo "FAIL BOARD is yes or no, not $BOARD" >&2; exit 1 ;;
esac
command -v xz >/dev/null || { echo "FAIL this needs xz: brew install xz" >&2; exit 1; }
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
# BUNDLE [ENTITLEMENTS]
sign() {
  local may=(); [[ -z "${2:-}" ]] || may=(--entitlements "$2")
  if [[ -n $app_id ]]; then codesign --force --options runtime $may --timestamp --sign "$app_id" "$1"
  else codesign --force --options runtime $may --timestamp=none --sign - "$1" 2>/dev/null; fi
  codesign --verify --strict "$1"
}

if [[ -n "${SYNTH_TOOLS:-}" ]]; then scripts/release/licences.sh --check
elif [[ "${SIGN:-}" == must ]]; then echo "FAIL the licence check needs SYNTH_TOOLS" >&2; exit 1
else echo "skip the licence check: SYNTH_TOOLS is not set"; fi

# the builder's own folders stay out of the files; the compilers' flags are split at spaces
[[ "$HOME$D$PWD" != *' '* ]] || { echo "FAIL the folders for this can't have a space in their names: $HOME, $D, $PWD" >&2; exit 1; }
export MACOSX_DEPLOYMENT_TARGET=11.0 RUSTFLAGS="--remap-path-prefix=$HOME=/build --remap-path-prefix=$D=/build/target --remap-path-prefix=$PWD=/build/synths"
export CXXFLAGS="-DCLAP_WRAPPER_LOGLEVEL=0 -ffile-prefix-map=$HOME=/build -ffile-prefix-map=$PWD=/build/synths" CFLAGS="-ffile-prefix-map=$HOME=/build"
export RUSTC_WRAPPER=   # none: a release is compiled from its sources, not from kache
arches=(${=ARCHES:-arm64 x86_64})
typeset -A rust=(arm64 aarch64-apple-darwin x86_64 x86_64-apple-darwin) called=(arm64 apple-silicon x86_64 intel)
for a in $arches; do
  [[ -n ${rust[$a]:-} ]] || { echo "FAIL ARCHES is arm64, x86_64 or both, not $a" >&2; exit 1; }
  # the app is built by itself: it can't hold synths that have a plug-in's entry points
  CARGO_TARGET_DIR="$D/plugins" cargo build --release --locked -j $J -p${^plugins} --features ${(j:,:)${plugins/%//plugin}} --target $rust[$a]
  CARGO_TARGET_DIR="$D/app" cargo build --release --locked -j $J -p synth-app --target $rust[$a]
  (( ! board )) || CARGO_TARGET_DIR="$D/app" cargo build --release --locked -j $J -p synth-pedalboard --target $rust[$a]
  step "ok   built for $a"
done

rm -rf "${OUT:?}"; mkdir -p "$OUT"
WORK=$(mktemp -d "$D/work.XXXX"); trap 'rm -rf "${WORK:?}"' EXIT
typeset -A dir=(component Components vst3 VST3) note=(vst3 "VST is a registered trademark of Steinberg Media Technologies GmbH.")
typeset -A said=(component "Audio Unit, for Logic, MainStage and GarageBand" vst3 "VST® 3, for most other music software")
finish() { plutil -replace LSMinimumSystemVersion -string 11.0 "$1/Contents/Info.plist"; sign "$1" "${2:-}"; }

# the plug-ins and the apps for one kind of processor
bundles() {
  local a=$1 O="$OUT/$1" p f from="$D/plugins/$rust[$1]/release"
  mkdir -p "$O"/{Components,VST3,CLAP,App,lib,resources}
  for p in $plugins; do
    named $p
    cp "$from/lib$CRATE.dylib" "$O/lib/$CRATE"
    # its name for itself is otherwise where cargo put it
    install_name_tool -id "@rpath/$NAME" "$O/lib/$CRATE" 2>/dev/null
    for f in component vst3; do bundle $f "$O/lib/$CRATE" "$O/$dir[$f]" $v; finish "$O/$dir[$f]/$NAME.$f"; done
    bundle clap "$O/lib/$CRATE" "$O/CLAP" $v; codesign --force --sign - --timestamp=none "$O/CLAP/$NAME.clap" 2>/dev/null || { echo "FAIL signing $NAME.clap" >&2; exit 1; }
  done
  app_bundle "$D/app/$rust[$a]/release/synth-app" "$O/App/Vintage Synths.app" $v app "For the voice that you play through a vocoder."
  finish "$O/App/Vintage Synths.app" app/entitlements.plist
  (( board )) || return 0
  # a guitar's input is a microphone to macOS: the bundle says why it asks, and the signature lets it
  app_bundle "$D/app/$rust[$a]/release/synth-pedalboard" "$O/App/Vintage Pedalboard.app" $v pedalboard "To hear the guitar that is plugged into your audio interface."
  finish "$O/App/Vintage Pedalboard.app" pedalboard/entitlements.plist
}
# runs one of these for each kind of processor at once, and stops if either fails
each() { local ids=() i bad=0; for i in $arches; do ( $1 $i ) & ids+=$!; done; for i in $ids; do ended $i || bad=1; done; (( ! bad )) || exit 1; }
each bundles
step "ok   $#plugins plug-ins in two formats, and $apps"

# FILE: sends it to Apple and waits. ANSWER, beside it, keeps what Apple said
notarise() {
  local answer="$WORK/${1:t}.json"
  xcrun notarytool submit "$1" --keychain-profile "$NOTARY_PROFILE" --wait --output-format json > "$answer" || true
  [[ "$(plutil -extract status raw "$answer" 2>/dev/null)" != Accepted ]] || return 0
  echo "FAIL Apple's notary said of ${1:t}: $(plutil -extract status raw "$answer" 2>/dev/null || echo nothing)" >&2
  xcrun notarytool log "$(plutil -extract id raw "$answer")" --keychain-profile "$NOTARY_PROFILE" >&2 || true
  return 1
}
# First the plug-ins and the app, for both processors at once: Apple doesn't say that it looks into an installer's scripts, where the archive is.
# Each then carries its own ticket, so that macOS needn't ask Apple.
if (( notary )); then
  mkdir "$WORK/first"; for a in $arches; do mkdir "$WORK/first/$a"; cp -R "$OUT/$a"/{App,Components,VST3} "$WORK/first/$a/"; done
  ditto -c -k --norsrc "$WORK/first" "$WORK/plug-ins.zip"; rm -rf "$WORK/first"
  notarise "$WORK/plug-ins.zip" || exit 1
  staple() { local b; for b in "$OUT/$1"/(App|Components|VST3)/*; do xcrun stapler staple -q "$b" || { echo "FAIL no ticket for ${b:t}" >&2; exit 1; }; done; }
  each staple
  step "ok   the plug-ins and the app are notarised"
fi

installer_for() {
  local a=$1 O="$OUT/$1" W="$WORK/$1" p f g about inner choices="" kb
  mkdir -p "$W"/{common,scripts,chosen,parts}
  # everything in one archive, as root's; COPYFILE_DISABLE leaves out Apple's extra files. A plug-in's two formats are nearly the same file, so they
  # stand together: apart, xz's window of 64 MiB, which is also what unpacking takes in memory, wouldn't reach from one to the other (24 MB, not 16.5)
  (cd "$O" && print -l App/* > "$W/order" && for f in Components/*; do print -l $f VST3/${f:t:r}.vst3; done >> "$W/order" \
    && COPYFILE_DISABLE=1 tar --format ustar --uid 0 --gid 0 --uname root --gname wheel -cf - -T "$W/order") | xz -T1 --lzma2=preset=6,dict=64MiB > "$W/scripts/files.tar.xz"
  # a choice installs a small file that names its place in the archive. ID, NAME IN THE ARCHIVE
  part() {
    mkdir "$W/chosen/$1"; echo "$2" > "$W/chosen/$1/$1"
    pkgbuild --quiet --root "$W/chosen/$1" --identifier "$ID.pick.$1" --version $v --min-os-version 11.0 --install-location "/Applications/Vintage Synths/.chosen" "$W/parts/$1.pkg"
    # what it takes on the disk is the bundle's size, not the small file's; productbuild reads it from here
    kb=$(du -sk "$O/$2" | cut -f1)
    pkgutil --expand "$W/parts/$1.pkg" "$W/part"; sed -i '' -E "s/installKBytes=\"[0-9]+\"/installKBytes=\"$kb\"/" "$W/part/PackageInfo"
    pkgutil --flatten "$W/part" "$W/parts/$1.pkg"; rm -rf "$W/part"
    choices+="<pkg-ref id=\"$ID.pick.$1\" version=\"$v\">$1.pkg</pkg-ref>"
  }
  choices+="<choice id=\"app\" title=\"Vintage Synths, the app\" description=\"Plays the synths without other music software.\"><pkg-ref id=\"$ID.pick.app\"/></choice>"
  part app "App/Vintage Synths.app"
  local first="<line choice=\"app\"/>"
  if (( board )); then
    choices+="<choice id=\"board\" title=\"Vintage Pedalboard, the app for a guitar\" description=\"Plays a guitar through the effects without other music software. It needs an audio interface.\"><pkg-ref id=\"$ID.pick.board\"/></choice>"
    part board "App/Vintage Pedalboard.app"; first+="<line choice=\"board\"/>"
  fi
  typeset -A group=(synth "" effect "")
  for p in $plugins; do
    named $p
    about=$(sed -n 's/^description = "\(.*\)"/\1/p' plugins/$p/Cargo.toml | sed 's/&/\&amp;/g; s/</\&lt;/g; s/"/\&quot;/g')
    inner=""
    for f in component vst3; do
      part $CRATE.$f "$dir[$f]/$NAME.$f"
      choices+="<choice id=\"$CRATE.$f\" title=\"$said[$f]\" description=\"${note[$f]:-}\"><pkg-ref id=\"$ID.pick.$CRATE.$f\"/></choice>"
      inner+="<line choice=\"$CRATE.$f\"/>"
    done
    choices+="<choice id=\"$CRATE\" title=\"$NAME\" description=\"$about\"/>"
    [[ "${KIND:-synth}" == synth ]] && g=synth || g=effect
    group[$g]+="<line choice=\"$CRATE\">$inner</line>"
  done
  # always installed, and last
  cp scripts/release/mac/Uninstall.command "$W/common/"; { cat LICENSE; printf '\n\n'; cat THIRD-PARTY.txt; } > "$W/common/Licences.txt"
  cp scripts/release/mac/postinstall "$W/scripts/"
  pkgbuild --quiet --root "$W/common" --scripts "$W/scripts" --identifier $ID.common --version $v --min-os-version 11.0 \
    --install-location "/Applications/Vintage Synths" "$W/parts/common.pkg"
  choices+="<pkg-ref id=\"$ID.common\" version=\"$v\">common.pkg</pkg-ref>"
  choices+="<choice id=\"synths\" title=\"Synths\"/><choice id=\"effects\" title=\"Effects and vocoder\"/>"
  choices+="<choice id=\"common\" title=\"Licences and uninstaller\" enabled=\"false\"><pkg-ref id=\"$ID.common\"/></choice>"
  cp LICENSE "$O/resources/LICENSE.txt"
  # the picture goes into the page itself: productbuild leaves out any file that its script doesn't name
  local logo=""; [[ ! -f scripts/release/mac/logo.png ]] || logo="<img src=\"data:image/png;base64,$(base64 -i scripts/release/mac/logo.png | tr -d '\n')\" width=\"96\" alt=\"\">"
  local for="Macs with Apple silicon"; [[ $a == arm64 ]] || for="Macs with an Intel processor"
  local without=""; (( board )) || without="s/ A second app[^.]*\\.//; s/lists the apps,/lists the app,/;"
  sed "$without s/NUMBER/$v/; s/PROCESSOR/$for/; s|<p>LOGO</p>|${logo:+<p>$logo</p>}|" scripts/release/mac/welcome.html > "$O/resources/welcome.html"
  cat > "$W/dist.xml" <<X
<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
<title>Vintage Synths $v</title>
<welcome file="welcome.html" mime-type="text/html"/>
<license file="LICENSE.txt"/>
<options customize="always" require-scripts="false" hostArchitectures="arm64,x86_64"/>
<domains enable_anywhere="false" enable_currentUserHome="true" enable_localSystem="true"/>
<installation-check script="fits()"/>
<script><![CDATA[$(sed "s/MADE_FOR/$a/" scripts/release/mac/fits.js)]]></script>
<volume-check><allowed-os-versions><os-version min="11.0"/></allowed-os-versions></volume-check>
<choices-outline>$first<line choice="synths">$group[synth]</line><line choice="effects">$group[effect]</line><line choice="common"/></choices-outline>
$choices
</installer-gui-script>
X
  xmllint --noout "$W/dist.xml"
  local PKG="$O/vintage-synths-$v-mac-$called[$a].pkg"; (( notary )) || PKG="${PKG%.pkg}-$([[ -n $pkg_id ]] && echo not-notarised || echo unsigned).pkg"
  local with=(); [[ -z $pkg_id ]] || with=(--sign "$pkg_id" --timestamp)
  productbuild --quiet --distribution "$W/dist.xml" --resources "$O/resources" --package-path "$W/parts" $with "$PKG"
  step "ok   ${PKG:t}, $(( $(stat -f%z "$PKG") / 1000000 )) MB"
  if (( notary )); then notarise "$PKG"; xcrun stapler staple -q "$PKG"; step "ok   ${PKG:t} is notarised"; fi
  (cd "$O" && shasum -a 256 "${PKG:t}" > "${PKG:t}.sha256")
}
each installer_for
if [[ -z $pkg_id ]]; then echo "UNSIGNED, for testing: macOS blocks them on other Macs until their user allows it. ${missing:+Missing from the keychain: ${(j:, :)missing}.}"
elif (( ! notary )); then echo "SIGNED BUT NOT NOTARISED, for testing only. Missing from the keychain: ${(j:, :)missing}."
else echo "Signed as $app_id, and notarised."; fi
for f in "$OUT"/*/*.pkg; do echo "made $f"; done
