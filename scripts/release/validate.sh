#!/bin/zsh
# Runs every validator over built plug-ins on this Mac: Steinberg's, pluginval, clap-validator, our own (scripts/formats.cpp) and Apple's auval.
#   scripts/release/validate.sh FOLDER [arm64|x86_64] [NAME ...]     FOLDER holds Components, VST3 and CLAP, as release/mac.sh leaves them
# CLAPS       the folder with the CLAPs, if it is another: they are not in the installer
# Needs SYNTH_TOOLS (release/tools.sh). x86_64 runs the Intel half under Rosetta. Makes no sound; pluginval opens each panel for a moment.
# Apple's validator sees only installed Audio Units. So as not to touch the ones you use, copies are put in ~/Library/Audio/Plug-Ins/Components
# under another name and maker's code (Dptt), and taken out again; Logic and MainStage must be closed. NO_AUVAL=1 leaves that part out.
set -euo pipefail
cd "${0:A:h}/../.."
source scripts/release/clap-fine.sh
: ${SYNTH_TOOLS:?run scripts/release/tools.sh and export SYNTH_TOOLS}
IN=${1:A}; CLAPS=${CLAPS:-$IN/CLAP}; arch=${2:-arm64}; (( $# > 1 )) && shift 2 || shift
OUT="$IN/checks/$arch"; rm -rf "$OUT"; mkdir -p "$OUT"
names=($@); (( $#names )) || names=("$IN"/VST3/*.vst3(:t:r))
clang++ -std=c++17 -O1 -Wno-format-security -arch $arch -I vendor/clap-wrapper/external/clap/include -I vendor/clap-wrapper/external/vst3sdk scripts/formats.cpp -o "$OUT/formats"
pluginval=("$SYNTH_TOOLS"/pluginval/pluginval.app/Contents/MacOS/pluginval) clap=("$SYNTH_TOOLS"/clap-validator/**/clap-validator(.N))

# what to run, and what it must say; the output is kept in OUT
run() {
  local kind=$1 n=$2 f="$OUT/$2.$1.txt" good=0
  case $kind in
    formats) arch -$arch "$OUT/formats" "$IN/VST3/$n.vst3/Contents/MacOS/$n" --ids > $f 2>/dev/null && good=1 ;;
    vst3) arch -$arch "$SYNTH_TOOLS/vst3-validator" "$IN/VST3/$n.vst3" > $f 2>&1 && grep -q ' 0 tests failed' $f && good=1 ;;
    clap) arch -$arch "$clap[1]" validate "$CLAPS/$n.clap" 2>&1 | sed $'s/\x1b\[[0-9;]*m//g' > $f; clap_fine $n $f && good=1 ;;
    pluginval) arch -$arch "$pluginval" --strictness-level 10 --timeout-ms 600000 --validate "$IN/VST3/$n.vst3" > $f 2>&1 && grep -q '^SUCCESS' $f && good=1 ;;
    auval) arch -$arch auval -v ${=3} Dptt > $f 2>&1 && grep -q 'AU VALIDATION SUCCEEDED' $f && good=1 ;;
  esac
  (( good )) && echo "ok   $kind $n" || echo "FAIL $kind $n: $f"
}
AT="$HOME/Library/Audio/Plug-Ins/Components"; put=() ids=()
take_out() { local i; for i in $ids; do pkill -P $i 2>/dev/null || true; done; (( $#put == 0 )) || rm -rf $put; }
trap take_out EXIT; trap 'exit 1' INT TERM
units=()
if [[ -z "${NO_AUVAL:-}" ]]; then
  if pgrep -x "Logic Pro" >/dev/null || pgrep -x MainStage >/dev/null; then echo "FAIL close Logic Pro and MainStage first, or set NO_AUVAL=1" >&2; exit 2; fi
  mkdir -p "$AT"
  for n in $names; do
    C="$AT/Release test $n.component"; put+="$C"; rm -rf "$C"; cp -R "$IN/Components/$n.component" "$C"
    p() { /usr/libexec/PlistBuddy -c "$1" "$C/Contents/Info.plist"; }
    for i in 0 1; do
      t=$(p "Print :AudioComponents:${i}:type" 2>/dev/null) || continue
      p "Set :AudioComponents:${i}:manufacturer Dptt"; p "Set :AudioComponents:${i}:name Release test: $n $i"
      units+="$n $i|$t $(p "Print :AudioComponents:${i}:subtype")"
    done
    codesign --force --sign - --options runtime --timestamp=none "$C" 2>/dev/null
  done
  # until the system has seen them all
  for i in {1..60}; do (( $(auval -a 2>/dev/null | grep -c Dptt) >= $#units )) && break; sleep .5; done
fi
SECONDS=0 jobs=()
for n in $names; do jobs+=("formats|$n" "vst3|$n" "clap|$n" "pluginval|$n"); done
for u in $units; do jobs+="auval|$u"; done
# eight at a time
turns="$OUT/turns"; mkfifo "$turns"; exec 6<>"$turns"; rm "$turns"; print -nu 6 ++++++++
for j in $jobs; do read -k 1 -u 6; { ( run "${(@s:|:)j}" ) || echo "FAIL ${j/|/ }: did not run"; print -nu 6 +; } >> "$OUT/summary.txt" & ids+=$!; done
# All have ended when the eight turns are back. Not `wait`: for a job that was stopped and went on meanwhile it gives that as a failure
for i in {1..8}; do read -k 1 -u 6; done; ids=()
sort "$OUT/summary.txt"
bad=$(grep -c '^FAIL' "$OUT/summary.txt" || true)
(( $(wc -l < "$OUT/summary.txt") == $#jobs )) || { echo "FAIL $#jobs jobs, and answers from $(( $(wc -l < "$OUT/summary.txt") ))"; exit 1; }
echo "$arch: $(( $#jobs - bad )) of $#jobs passed in $SECONDS s"
(( bad == 0 ))
