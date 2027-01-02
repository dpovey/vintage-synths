#!/bin/zsh
# Opens finished plug-ins on threads with little stack, as a host's own may have: each is made, started, played, given its state, set to another rate, bounced and closed (scripts/small_stack.cpp).
#   scripts/release/small-stack.sh PLUG-IN|FOLDER ...     .component, .vst3, .clap, or cargo's .dylib; of a folder, all that lie in it and in its folders
# KB      the stack, 512 if not given: what macOS gives every thread but a program's first. Rounded up to whole pages of 16 kB
# ARCH    arm64 or x86_64, this Mac's own if not given; x86_64 runs under Rosetta
# ALL=1   prints a line for each, with the kB that every step took, and not only what failed
# Exits with 1 if one failed, or if there was none. Six at a time, or SYNTH_CORES.
set -euo pipefail
here="${0:A:h:h:h}" kb=$(( (${KB:-512} + 15) / 16 * 16 )) arch=${ARCH:-$(uname -m)}
(( $# )) || { sed -n '2,8s/^# \{0,1\}//p' "$0"; exit 2; }
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
V="$here/vendor/clap-wrapper/external"
clang++ -std=c++17 -O1 -Wno-format-security -arch $arch -I "$V/clap/include" -I "$V/vst3sdk" -framework AudioToolbox -framework CoreFoundation "$here/scripts/small_stack.cpp" -o "$T/small_stack"
for at in "$@"; do
  # a bundle is one plug-in, and what lies in it isn't looked at
  [[ -e $at ]] || { echo "FAIL there is no $at" >&2; exit 1; }
  find "${at:A}" \( -name '*.component' -o -name '*.vst3' -o -name '*.clap' -o -name '*.dylib' \) -prune -print
done | sort -u > "$T/all"
# one that hangs is ended too. The synths' own folders stay as they are: HOME is another
mkdir "$T/home"
export HOME="$T/home" T kb arch
tr '\n' '\0' < "$T/all" | xargs -0 -n 1 -P ${SYNTH_CORES:-6} /bin/zsh -fc '
  f=$(mktemp "$T/said.XXXXXX")
  perl -e "alarm 60; exec @ARGV" arch -$arch "$T/small_stack" $kb "$1" > $f 2> $f.err; s=$?
  (( s )) || ! grep -q "^ok" $f || exit 0
  grep -q "^FAIL" $f || echo "FAIL ${1:t}: ended with $s: $(tail -1 $f.err)" >> $f' one || true
n=$(wc -l < "$T/all" | tr -d ' ')
cat "$T"/said.?????? 2>/dev/null | grep -E '^(ok|FAIL) ' > "$T/result" || true   # the wrapper talks too
good=$(grep -c '^ok' "$T/result" || true) bad=$(grep -c '^FAIL' "$T/result" || true)
if [[ -n ${ALL:-} ]]; then sort "$T/result"; else grep '^FAIL' "$T/result" | sort || true; fi
(( n && good && ! bad )) && echo "ok   $good plug-ins in $n files run on $kb kB of stack ($arch)" || { echo "FAIL of $n files: $good plug-ins run on $kb kB of stack, $bad fail ($arch)"; exit 1; }
