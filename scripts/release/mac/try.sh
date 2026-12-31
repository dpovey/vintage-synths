#!/bin/zsh
# Really installs a Mac installer over 0.3.0, for everyone and then for one user, and uninstalls it. For a Mac that is thrown away afterwards, as
# GitHub's are: it replaces and removes the synths of whoever runs it, so it stops anywhere else.
#   scripts/release/mac/try.sh NEW.pkg 0.3.0.pkg WRONG.pkg      WRONG.pkg is the one for the other processor
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]] || { echo "FAIL this is for GitHub's Macs only" >&2; exit 1; }
new=$1 old=$2 wrong=$3 ID=dev.dpvy.vintage-synths bad=0 a=$(uname -m)
ok() { echo "ok   $1"; }; fail() { echo "FAIL $1"; bad=1; }
# PLACE: our bundles there, by their identifier
ours() { local b; for b in "$1"/Library/Audio/Plug-Ins/*/*(N) "$1/Applications/Vintage Synths"/*.app(N); do
  [[ "$(plutil -extract CFBundleIdentifier raw "$b/Contents/Info.plist" 2>/dev/null)" != dev.dpvy.* ]] || echo "${b#$1/}"; done; }
records() { pkgutil --volume "${1:-/}" --pkgs 2>/dev/null | grep "^$ID\." || true; }

# AT as our paths start, TARGET as the installer calls it, SUDO
round() {
  local at=$1 target=$2 as=$3 who=$4 b list
  $=as installer -pkg "$old" -target $target > old.txt 2>&1 || { fail "$who: 0.3.0: $(tail -1 old.txt)"; return; }
  (( $(ours "$at" | grep -c CLAP) == 30 )) || fail "$who: 0.3.0 did not leave its 30 CLAPs: $(ours "$at" | wc -l)"
  for n in 1 2; do
    $=as installer -pkg "$new" -target $target -verboseR > new.txt 2>&1 || { fail "$who, time $n: $(tail -3 new.txt)"; grep -i 'postinstall\|could not' /var/log/install.log | tail -20; return; }
    list="$at/Applications/Vintage Synths/Installed.txt"
    [[ "$(ours "$at" | sed 's#^Library/Audio/Plug-Ins/##; s#^Applications/Vintage Synths/#App/#' | sort)" == "$(cat "$list")" ]] && ok "$who, time $n: $(wc -l < "$list" | tr -d ' ') bundles, as listed, and no CLAP" || fail "$who, time $n: the list and the files differ"
    for b in "$at"/Library/Audio/Plug-Ins/VST3/*.vst3 "$at/Applications/Vintage Synths"/*.app; do [[ "$(lipo -archs "$b"/Contents/MacOS/*)" == $a ]] || fail "$who: ${b:t} is still the old one"; done
    [[ -z "$(records "$at" | grep -vE '\.(pick\..*|common)$')" ]] && ok "$who, time $n: the records of 0.3.0 are gone" || fail "$who: left of 0.3.0's records: $(records "$at" | grep -v pick)"
    [[ -z "$(print "$at/Applications/Vintage Synths"/.*(N))" ]] || fail "$who: left over: $(ls -A "$at/Applications/Vintage Synths")"
  done
  auval -v aumu Mo82 Dpvy > auval.txt 2>&1 && ok "$who: Apple's validator opens Mono-R82" || echo "     $who: auval: $(tail -2 auval.txt)"
  "$at/Applications/Vintage Synths/Uninstall.command" --yes > un.txt 2>&1 || fail "$who: the uninstaller: $(tail -2 un.txt)"
  [[ -z "$(ours "$at")$(records "$at")" && ! -e "$at/Applications/Vintage Synths" ]] && ok "$who: the uninstaller leaves nothing" || fail "$who: left behind: $(ours "$at" | head -3) $(records "$at" | head -3)"
}
if [[ $a == arm64 ]]; then
  sudo installer -pkg "$wrong" -target / > wrong.txt 2>&1 && ok "the Intel one can be installed on Apple silicon" || fail "the Intel one on Apple silicon: $(tail -2 wrong.txt)"
  "/Applications/Vintage Synths/Uninstall.command" --yes > /dev/null
else
  sudo installer -pkg "$wrong" -target / > wrong.txt 2>&1 && fail "the Apple silicon one installs on Intel" || ok "the Apple silicon one refuses an Intel Mac: $(tail -1 wrong.txt)"
fi
round "" / sudo "for everyone"
round "$HOME" CurrentUserHomeDirectory "" "for one user"
(( ! bad )) && echo "all passed" || { echo "some failed"; exit 1; }
