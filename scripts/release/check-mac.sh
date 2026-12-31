#!/bin/zsh
# Checks the Mac installer that mac.sh made, without installing it: expands it, and tests the very files it would put on a Mac.
#   scripts/release/check-mac.sh FOLDER/out        needs SYNTH_TOOLS (tools.sh), and Logic and MainStage closed: see validate.sh
# NO_X86=1 leaves out the Intel half, which runs under Rosetta.
set -euo pipefail
cd "${0:A:h}/../.."
source scripts/bundles.sh
OUT=${1:A}; export CLAPS="$OUT/CLAP"; pkg=("$OUT"/*.pkg); pkg=$pkg[1]; X="$OUT/expanded"; rm -rf "${X:?}"
v=$(version); plugins=(plugins/*/bundle.env(:h:t)); bad=0
ok() { echo "ok   $1"; }; fail() { echo "FAIL $1"; bad=1; }
pkgutil --expand-full "$pkg" "$X"
installer -pkg "$pkg" -showChoicesXML -target / > "$X/choices.xml" 2>/dev/null
# the files go to one folder in the shape of a disk, each where its part says
R="$X/disk"
for part in "$X"/*.pkg; do
  at=$(xmllint --xpath 'string(/pkg-info/@install-location)' "$part/PackageInfo")
  mkdir -p "$R$at"; mv "$part"/Payload/*(N) "$R$at/"
  grep -q '<relocate' "$part/PackageInfo" && [[ -n "$(xmllint --xpath '/pkg-info/relocate/*' "$part/PackageInfo" 2>/dev/null)" ]] && fail "${part:t} may be put elsewhere"
done
P="$R/Library/Audio/Plug-Ins" A="$R/Applications/Vintage Synths"
want=(); for p in $plugins; do named $p; want+=("$P/Components/$NAME.component" "$P/VST3/$NAME.vst3"); done
want+=("$A/Vintage Synths.app"); got=("$P"/*/*(N) "$A"/*.app(N))
want=(${(o)want}); got=(${(o)got})
[[ "${(F)want}" == "${(F)got}" ]] && ok "$#got bundles, and nothing else" || fail "the bundles differ: ${${got:|want}[*]:t} ${${want:|got}[*]:t}"
[[ -x "$A/Uninstall.command" && -s "$A/Licences.txt" ]] && ok "uninstaller and licences" || fail "no uninstaller or licences"
# inside the page: productbuild leaves out a file that its script doesn't name
[[ "$(xmllint --html --xpath 'concat(count(//img), " ", //img/@src)' "$X/Resources/welcome.html" 2>/dev/null)" == "1 data:image/png;base64,$(base64 -i scripts/release/mac/logo.png)" ]] \
  && ok "the first page has its picture" || fail "the first page lacks its picture"
(( $(grep -c '<key>choiceIdentifier</key>' "$X/choices.xml") >= 3 * $#plugins )) && ok "a choice of each plug-in and format" || fail "choices"

wrong=()
for b in $got; do
  exe="$b/Contents/MacOS/$(plutil -extract CFBundleExecutable raw "$b/Contents/Info.plist")"
  [[ "$(lipo -archs "$exe")" == *x86_64* && "$(lipo -archs "$exe")" == *arm64* ]] || wrong+="${b:t} is not universal"
  [[ "$(plutil -extract CFBundleShortVersionString raw "$b/Contents/Info.plist")" == $v ]] || wrong+="${b:t} is not $v"
  codesign --verify --strict --deep "$b" 2>/dev/null || wrong+="${b:t}'s signature is broken"
  [[ "$(codesign -dv "$b" 2>&1)" == *flags=*runtime* ]] || wrong+="${b:t} lacks the hardened runtime"
  for a in arm64 x86_64; do [[ "$(vtool -arch $a -show-build "$exe")" == *(minos|version)' 11.0'* ]] || wrong+="${b:t} $a is not for macOS 11"; done
  [[ -z "$(otool -L "$exe" | grep '^	' | grep -vE "^	(/System/Library/|/usr/lib/|@rpath/${exe:t} )")" ]] || wrong+="${b:t} needs a library that is not part of macOS"
  # the home folder of whoever built it
  (( $(strings -a "$exe" | grep -cF -e "$HOME" -e "$PWD" -e "${OUT:h}") == 0 )) || wrong+="${b:t} contains the builder's folder"
done
(( $#wrong == 0 )) && ok "universal, version $v, macOS 11, hardened runtime, no strange libraries or paths" || { bad=1; print -l "FAIL "${^wrong}; }
scripts/own_names.py check "$P"/*/*(N) || bad=1
pkgutil --check-signature "$pkg" | sed -n '2p' | sed 's/^ */     the installer: /' || true
gate=$(spctl --assess --type install -vv "$pkg" 2>&1) || true; print -l "     Gatekeeper: "${^${(f)gate}}
# mac.sh names a file that macOS will block -unsigned or -not-notarised
if [[ $pkg != *-(unsigned|not-notarised).pkg ]]; then
  [[ $gate == *": accepted"* && $gate == *"source=Notarized Developer ID"* ]] && xcrun stapler validate -q "$pkg" && ok "signed, notarised, and Apple's ticket is in the file" || fail "macOS would block it, or would have to ask Apple first"
fi

# what a project knows them by must be as in the last release, whose list is kept in the repository
app="$A/Vintage Synths.app/Contents/MacOS/Vintage Synths"
{ "$app" --silent --data "$X/app-arm" --tour --for 6 | grep '^peak' >/dev/null && echo "ok   the app, hardened, opens every panel" || echo "FAIL the app"; } > "$X/app.txt" 2>/dev/null
if [[ -n "${NO_X86:-}" ]]; then echo "skip the app under Rosetta" >> "$X/app.txt"; else { arch -x86_64 "$app" --silent --data "$X/app-x86" --tour --for 12 | grep '^peak' >/dev/null && echo "ok   the app under Rosetta" || echo "FAIL the app under Rosetta"; } >> "$X/app.txt" 2>/dev/null; fi
cat "$X/app.txt"; ! grep -q FAIL "$X/app.txt" || bad=1
rm -rf "$OUT/checks"; mkdir -p "$OUT/checks"
scripts/release/validate.sh "$P" arm64 | grep -v '^ok' || true
ln -sfn "$P/checks/arm64" "$OUT/checks/arm64"
cat "$P"/checks/arm64/*.formats.txt | grep '^id' | sed 's/^id   //' > "$OUT/ids.txt"
clang -O1 -w -fobjc-arc -framework AppKit -framework AudioToolbox -framework AudioUnit -framework CoreAudioKit scripts/auhost.m -o "$X/auhost"
clang -O2 -fobjc-arc -framework AppKit -framework AudioToolbox -framework AudioUnit -framework CoreAudioKit scripts/panels.m -o "$X/panels"
"$X/panels" "$P"/Components/*.component 2>/dev/null | grep -v clap-wrapper || { bad=1; echo "FAIL not every panel opens when all are in one host"; }
for p in $plugins; do
  named $p; i=0
  while u=$(plutil -extract AudioComponents.$i json -o - "$P/Components/$NAME.component/Contents/Info.plist" 2>/dev/null); do
    t=$(plutil -extract type raw - <<< $u) s=$(plutil -extract subtype raw - <<< $u)
    echo "$NAME au $t $s $(plutil -extract manufacturer raw - <<< $u)" >> "$OUT/ids.txt"
    [[ $t == aumu ]] && unit=$s || unit="$t:$s@$i"
    echo "$NAME order $s $("$X/auhost" "$P/Components/$NAME.component/Contents/MacOS/$NAME" $unit ids 2>/dev/null | tail -1)" >> "$OUT/ids.txt"; (( ++i ))
  done
done
units=$(grep -c ' au ' "$OUT/ids.txt")
[[ $units -ge $#plugins && $(grep -c ' vst3 ' "$OUT/ids.txt") == $units && $(grep -cE ' order .{4} [0-9]' "$OUT/ids.txt") == $units ]] || fail "the list of IDs is short"
grep -q '^FAIL' "$P/checks/arm64/summary.txt" && bad=1
if [[ -z "${NO_X86:-}" ]]; then NO_AUVAL=1 scripts/release/validate.sh "$P" x86_64 | grep -v '^ok' || true; ! grep -q '^FAIL' "$P/checks/x86_64/summary.txt" || bad=1; fi
scripts/release/ids.py "$OUT/ids.txt" || bad=1
(( bad == 0 )) && echo "all passed" || { echo "some failed"; exit 1; }
