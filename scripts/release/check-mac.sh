#!/bin/zsh
# Checks a Mac installer that mac.sh made, without installing it: takes it apart, lets its own script unpack it into a folder in the shape of a
# disk, and tests those files.
#   scripts/release/check-mac.sh FOLDER/out/arm64     or x86_64; needs SYNTH_TOOLS (tools.sh), and for arm64 Logic and MainStage closed: see validate.sh
#   BOARD=yes or no   says whether the pedalboard has to be in it; otherwise it only tells
# The Intel one runs under Rosetta on Apple silicon, and then without auval. Both can be checked at once.
set -euo pipefail
cd "${0:A:h}/../.."
source scripts/bundles.sh
OUT=${1:A}; export CLAPS="$OUT/CLAP"; pkg=("$OUT"/*.pkg); pkg=$pkg[1]; X="$OUT/expanded"; rm -rf "${X:?}"
v=$(version); plugins=(plugins/*/bundle.env(:h:t)); bad=0
board=0 apps="Vintage Synths.app"; [[ ! -d "$OUT/App/Vintage Pedalboard.app" ]] || board=1 apps="Vintage Pedalboard.app Vintage Synths.app"   # mac.sh can leave it out
a=$(lipo -archs "$OUT/App/Vintage Synths.app/Contents/MacOS/Vintage Synths")
ok() { echo "ok   $1"; }; fail() { echo "FAIL $1"; bad=1; }
pkgutil --expand-full "$pkg" "$X"
installer -pkg "$pkg" -showChoicesXML -target / > "$X/choices.xml" 2>/dev/null
case "$a ${pkg:t}" in "arm64 "*-apple-silicon*|"x86_64 "*-intel*) ;; *) fail "${pkg:t} holds files for $a" ;; esac
(( board )) && has=yes || has=no
[[ "${BOARD:-$has}" == $has ]] && ok "the pedalboard is in it: $has" || fail "the pedalboard is in it: $has, not $BOARD"
(( board )) || ! grep -qi "pedalboard\|second app\|the apps" "$X/Resources/welcome.html" "$X/Distribution" && ok "its pages say so" || fail "a page speaks of the pedalboard, which is not in it"
grep -q "== ('$a' == 'arm64')" "$X/Distribution" && ok "it asks for a Mac with $a" || fail "it doesn't ask which processor the Mac has"

# ROOT [NAME ...]: installs into ROOT what was ticked, all if none is named, as the installer would: each part's files where it says, then the script
put_in() {
  local to=$1 part at; shift
  for part in "$X"/*.pkg; do
    [[ ${part:t} == common.pkg || $# == 0 || " $* " == *" ${part:t:r} "* ]] || continue
    at=$(xmllint --xpath 'string(/pkg-info/@install-location)' "$part/PackageInfo")
    mkdir -p "$to$at"; cp -R "$part"/Payload/* "$to$at/"
  done
  "$X/common.pkg/Scripts/postinstall" "$pkg" "$to/Applications/Vintage Synths" "$to" "$to"
}
R="$X/disk"
put_in "$R" && ok "its script unpacked everything" || fail "its script failed"
P="$R/Library/Audio/Plug-Ins" A="$R/Applications/Vintage Synths"
want=(); for p in $plugins; do named $p; want+=("$P/Components/$NAME.component" "$P/VST3/$NAME.vst3"); done
want+=("$A/Vintage Synths.app"); (( ! board )) || want+=("$A/Vintage Pedalboard.app"); got=("$P"/*/*(N) "$A"/*.app(N))
want=(${(o)want}); got=(${(o)got})
[[ "${(F)want}" == "${(F)got}" ]] && ok "$#got bundles, and nothing else" || fail "the bundles differ: ${${got:|want}[*]:t} ${${want:|got}[*]:t}"
[[ -x "$A/Uninstall.command" && -s "$A/Licences.txt" ]] && ok "uninstaller and licences" || fail "no uninstaller or licences"
left=("$A"/*(ND:t)); [[ "$left" == "Installed.txt Licences.txt Uninstall.command $apps" ]] && ok "nothing left over" || fail "left in the folder: $left"

# some of it only, over an older copy, a damaged archive, and the uninstaller; on two plug-ins, in a folder of its own
S="$X/some" L="$X/some/Library/Audio/Plug-Ins"; named monor82; one="$NAME" c1=$CRATE; named tape70; two="$NAME" c2=$CRATE
put_in "$S" $c1.vst3 $c2.component
[[ "$(cd "$L" && print -l */*)" == "Components/$two.component"$'\n'"VST3/$one.vst3" && ! -e "$S/Applications/Vintage Synths/Vintage Synths.app" ]] && ok "only what was ticked" || fail "not only what was ticked: $(cd "$L" && print -l */*)"
touch "$L/VST3/$one.vst3/old"; put_in "$S" $c1.vst3 app
[[ ! -e "$L/VST3/$one.vst3/old" && $(wc -l < "$S/Applications/Vintage Synths/Installed.txt") -eq 3 ]] && ok "an older copy is replaced, and the list keeps what was there" || fail "installing over an older copy"
[[ "$(stat -f%Lp "$S/Applications/Vintage Synths/Installed.txt")" == 644 ]] && ok "everyone can read the list" || fail "the uninstaller couldn't read the list of an installation for everyone"
kb=$(grep -o 'installKBytes="[0-9]*"' "$X/Distribution" | tr -dc '0-9\n' | awk '{ s += $1 } END { print s }'); was=$(du -sk "$P" "$A" | awk '{ s += $1 } END { print s }')
(( kb > was * 9 / 10 && kb < was * 11 / 10 )) && ok "it says that it needs $(( kb / 1000 )) MB" || fail "it says that it needs $kb KB, and takes $was"
# cut off between taking the old copy away and putting the new one there; then a run with other choices
mkdir -p "$S/Applications/Vintage Synths/.old/VST3"; mv "$L/VST3/$one.vst3" "$S/Applications/Vintage Synths/.old/VST3/"; put_in "$S" $c2.component
[[ -e "$L/VST3/$one.vst3/Contents/Info.plist" ]] && ok "a run that was cut off is put right by the next" || fail "a run that was cut off loses a plug-in"
# killed in the middle, by an mv that ends the script at its fourth move: the app and one plug-in are in, and so have to be in the list
mkdir "$X/bin"; print -l '#!/bin/sh' 'echo x >> "$COUNT"; [ $(wc -l < "$COUNT") -lt 4 ] || { kill -9 $PPID; exit 1; }; exec /bin/mv "$@"' > "$X/bin/mv"; chmod +x "$X/bin/mv"
cut="$X/cut"; COUNT="$X/count" PATH="$X/bin:$PATH" put_in "$cut" $c1.vst3 $c2.vst3 app 2>/dev/null && fail "the run wasn't cut off" || true
there=("$cut/Library/Audio/Plug-Ins"/*/*(N) "$cut/Applications/Vintage Synths"/*.app(N)); missing=(); for b in $there; do grep -qE "^[A-Za-z0-9]+/${b:t}\$" "$cut/Applications/Vintage Synths/Installed.txt" || missing+=${b:t}; done
(( $#there == 2 && ! $#missing )) && ok "a run that is killed leaves nothing unlisted" || fail "a killed run: $#there there, not listed: $missing"
rm -rf "${cut:?}"
# a place that can't be written to
touch "$L/VST3/$one.vst3/old"; chmod 555 "$L/VST3"
if put_in "$S" $c1.vst3 2>/dev/null; then fail "it says it replaced a plug-in that it couldn't"
else chmod 755 "$L/VST3"; [[ -e "$L/VST3/$one.vst3/old" ]] && ok "what it can't replace stays" || fail "what it couldn't replace is gone"; fi
chmod 755 "$L/VST3"
touch "$L/VST3/$one.vst3/old"; whole="$X/common.pkg/Scripts/files.tar.xz"; mv "$whole" "$X/whole"; head -c 3000000 "$X/whole" > "$whole"
if put_in "$S" 2>/dev/null; then fail "a damaged archive counts as installed"
else [[ -e "$L/VST3/$one.vst3/old" && -z "$(print "$S/Applications/Vintage Synths"/.(new|old|chosen)(N))" && ! -e "$L/VST3/$two.vst3" ]] && ok "a damaged archive leaves the older copy" || fail "a damaged archive left a mess"; fi
mv "$X/whole" "$whole"
# not ours, though the list has them: another maker's, and one outside the folders
cp -R "$L/VST3/$one.vst3" "$L/VST3/Theirs.vst3"; plutil -replace CFBundleIdentifier -string com.example.theirs "$L/VST3/Theirs.vst3/Contents/Info.plist"; mkdir "$S/Outside.vst3"
print -l VST3/Theirs.vst3 VST3/../../../../Outside.vst3 >> "$S/Applications/Vintage Synths/Installed.txt"
chmod 000 "$S/Applications/Vintage Synths/Installed.txt"
if HOME="$S" "$S/Applications/Vintage Synths/Uninstall.command" --yes --mine > "$X/uninstall.txt" 2>&1; then fail "the uninstaller says it is done without having read the list"
else [[ -e "$L/VST3/$one.vst3" && -e "$S/Applications/Vintage Synths/Installed.txt" ]] && ok "without its list the uninstaller leaves everything" || fail "without its list the uninstaller removed something"; fi
chmod 644 "$S/Applications/Vintage Synths/Installed.txt"
HOME="$S" "$S/Applications/Vintage Synths/Uninstall.command" --yes --mine > "$X/uninstall.txt" || fail "the uninstaller: $(tail -1 "$X/uninstall.txt")"
[[ "$(cd "$L" && print -l */*(N))" == VST3/Theirs.vst3 && -d "$S/Outside.vst3" && ! -e "$S/Applications/Vintage Synths" ]] && ok "the uninstaller takes out ours and nothing else" || fail "the uninstaller: $(cat "$X/uninstall.txt")"
rm -rf "${S:?}"
# inside the page: productbuild leaves out a file that its script doesn't name
[[ "$(xmllint --html --xpath 'concat(count(//img), " ", //img/@src)' "$X/Resources/welcome.html" 2>/dev/null)" == "1 data:image/png;base64,$(base64 -i scripts/release/mac/logo.png)" ]] \
  && ok "the first page has its picture" || fail "the first page lacks its picture"
(( $(grep -c '<key>choiceIdentifier</key>' "$X/choices.xml") >= 3 * $#plugins )) && ok "a choice of each plug-in and format" || fail "choices"

wrong=()
for b in $got; do
  exe="$b/Contents/MacOS/$(plutil -extract CFBundleExecutable raw "$b/Contents/Info.plist")"
  [[ "$(lipo -archs "$exe")" == $a ]] || wrong+="${b:t} is for $(lipo -archs "$exe")"
  [[ "$(plutil -extract CFBundleShortVersionString raw "$b/Contents/Info.plist")" == $v ]] || wrong+="${b:t} is not $v"
  codesign --verify --strict --deep "$b" 2>/dev/null || wrong+="${b:t}'s signature is broken"
  [[ "$(codesign -dv "$b" 2>&1)" == *flags=*runtime* ]] || wrong+="${b:t} lacks the hardened runtime"
  [[ "$(vtool -show-build "$exe")" == *(minos|version)' 11.0'* ]] || wrong+="${b:t} is not for macOS 11"
  [[ $pkg == *-(unsigned|not-notarised).pkg ]] || xcrun stapler validate -q "$b" || wrong+="${b:t} doesn't carry Apple's ticket"
  [[ -z "$(otool -L "$exe" | grep '^	' | grep -vE "^	(/System/Library/|/usr/lib/|@rpath/${exe:t} )")" ]] || wrong+="${b:t} needs a library that is not part of macOS"
  # the home folder of whoever built it
  (( $(strings -a "$exe" | grep -cF -e "$HOME" -e "$PWD" -e "${OUT:h}") == 0 )) || wrong+="${b:t} contains the builder's folder"
done
(( $#wrong == 0 )) && ok "for $a only, version $v, macOS 11, hardened runtime, no strange libraries or paths" || { bad=1; print -l "FAIL "${^wrong}; }
scripts/own_names.py check "$P"/*/*(N) || bad=1
pkgutil --check-signature "$pkg" | sed -n '2p' | sed 's/^ */     the installer: /' || true
gate=$(spctl --assess --type install -vv "$pkg" 2>&1) || true; print -l "     Gatekeeper: "${^${(f)gate}}
# mac.sh names a file that macOS will block -unsigned or -not-notarised
if [[ $pkg != *-(unsigned|not-notarised).pkg ]]; then
  [[ $gate == *": accepted"* && $gate == *"source=Notarized Developer ID"* ]] && xcrun stapler validate -q "$pkg" && ok "signed, notarised, and Apple's ticket is in the file" || fail "macOS would block it, or would have to ask Apple first"
fi

# what a project knows them by must be as in the last release, whose list is kept in the repository
app="$A/Vintage Synths.app/Contents/MacOS/Vintage Synths"
arch -$a "$app" --silent --data "$X/app-data" --tour --for 12 2>/dev/null | grep '^peak' >/dev/null && ok "the app, hardened, opens every panel" || fail "the app"
[[ -n "$(plutil -extract NSMicrophoneUsageDescription raw "$A/Vintage Synths.app/Contents/Info.plist" 2>/dev/null)" && "$(codesign -d --entitlements - --xml "$A/Vintage Synths.app" 2>/dev/null)" == *com.apple.security.device.audio-input* ]] \
  && ok "the app may ask for a voice" || fail "macOS wouldn't let the app hear a voice"
# with devices that don't exist, so no input is opened and nothing is heard
if (( board )); then
  B="$A/Vintage Pedalboard.app"
  [[ -n "$(plutil -extract NSMicrophoneUsageDescription raw "$B/Contents/Info.plist" 2>/dev/null)" && "$(codesign -d --entitlements - --xml "$B" 2>/dev/null)" == *com.apple.security.device.audio-input* ]] \
    && ok "the pedalboard may ask for the guitar" || fail "macOS wouldn't let the pedalboard hear a guitar"
  said=$(arch -$a "$B/Contents/MacOS/Vintage Pedalboard" --made-up --background --data "$X/board-data" --every --for 6 2>/dev/null) && ended=1 || ended=0   # it saves the board as it closes, after it has said this
  [[ $said =~ 'load ([0-9.]+) %, ([0-9]+) of ([0-9]+) panels drawn' ]] && (( ended && match[1] > 0 && match[3] > 0 && match[2] == match[3] )) && ok "the pedalboard, hardened: $said" || fail "the pedalboard: $said$( (( ended )) || echo ", and it did not end well")"
fi
# a host may make a plug-in on a thread with 512 kB of stack
ARCH=$a scripts/release/small-stack.sh "$P" || bad=1
rm -rf "$OUT/checks"; mkdir -p "$OUT/checks"
# Apple's validator is for the Mac's own processor
[[ $a == "$(uname -m)" ]] || export NO_AUVAL=1
[[ -z "${NO_AUVAL:-}" ]] || echo "     without Apple's validator"
scripts/release/validate.sh "$P" $a > "$X/validated.txt" && validated=1 || validated=0
grep -v '^ok' "$X/validated.txt" || true
(( validated )) || fail "the validators"
ln -sfn "$P/checks/$a" "$OUT/checks/$a"
cat "$P"/checks/$a/*.formats.txt | grep '^id' | sed 's/^id   //' > "$OUT/ids.txt"
clang -arch $a -O1 -w -fobjc-arc -framework AppKit -framework AudioToolbox -framework AudioUnit -framework CoreAudioKit scripts/auhost.m -o "$X/auhost"
clang -arch $a -O2 -fobjc-arc -framework AppKit -framework AudioToolbox -framework AudioUnit -framework CoreAudioKit scripts/panels.m -o "$X/panels"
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
! grep -q '^FAIL' "$P/checks/$a/summary.txt" || bad=1
scripts/release/ids.py "$OUT/ids.txt" || bad=1
(( bad == 0 )) && echo "all passed" || { echo "some failed"; exit 1; }
