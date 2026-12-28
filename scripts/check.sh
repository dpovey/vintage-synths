#!/bin/zsh
# Everything that can be checked without Logic, a keyboard or ears. Opens a test window for a few seconds; no sound.
set -euo pipefail
cd "${0:A:h}/.."
mkdir -p target/check
P=(-p synth-dsp -p synth-surface -p synth-panel -p synth-plugin -p mono82 -p poly78)
cargo test -q -j 6 $P > target/check/tests.txt 2>&1 || { grep -E 'panicked|FAILED|^error' target/check/tests.txt; exit 1; }
grep -c . target/check/tests.txt >/dev/null && awk '/^test result/ {n += $4} END {print n " tests passed"}' target/check/tests.txt
for p in mono82 poly78; do
  if cargo tree -p $p -e normal --prefix none -f '{p} {l}' | grep -vE 'LGPL.* OR |MIT' | grep GPL; then echo "GPL code in $p" >&2; exit 1; fi
done
clang -O2 -fobjc-arc -framework AppKit -framework AudioToolbox -framework AudioUnit -framework CoreAudioKit scripts/auhost.m -o target/auhost
for p in mono82 poly78; do scripts/bundle.sh $p 2>&1 | tail -1; done
use() { DYLIB=target/bundle/$1.component/Contents/MacOS/$1; SUB=$2; echo "-- $1"; }
host() { target/auhost $DYLIB $SUB "$@" | grep -v clap-wrapper; }
expect() { local want="$1"; shift; local got; got=$(host "$@" | grep ' = ' | tail -1); [[ "$got" == ${~want} ]] && echo "ok   $want" || { echo "FAIL wanted $want, got $got"; exit 1; }; }

use Mono-82 Mo82
host midi 90 45 64 run 1 midi 80 45 0 run 1.5 run .5 state
# a mouse drag on the cutoff fader (points, title bar excluded), a switch click, a preset
expect 'Cutoff = 0.8*'     open drag 53 342 -24 get Cutoff
expect 'Range = 3.0000'    open click 293 184 get Range
expect 'Resonance = 0.3500' open click 865 27 click 865 27 get Resonance
# a Launchkey MK4 encoder (channel 16, CC 21 as MK3; value 0x10) far from the cutoff: must wait; then crosses it
expect 'Cutoff = 0.6000'   open midi BF 15 10 run .1 click 480 60 get Cutoff
expect 'Cutoff = 0.7*'     open midi BF 15 10 run .1 midi BF 15 60 run .1 click 480 60 click 480 60 get Cutoff
# learn: right-click the resonance fader, turn CC 74 on channel 1
expect 'Resonance = 0.75*'  open rclick 101 390 midi B0 4A 0E run .1 midi B0 4A 60 run .1 click 480 60 click 480 60 get Resonance
host open midi 90 30 64 midi BF 15 10 run .1 rclick 101 390 shot target/check/learn.png
host open click 865 27 click 865 27 click 865 27 click 480 60 midi 90 24 64 shot target/check/preset.png

use Poly-78 Po78
host midi 90 30 64 midi 90 34 64 midi 90 37 64 midi 90 3B 64 midi 90 3E 64 run 1 state
host open midi 90 30 64 midi 90 34 64 midi 90 37 64 shot target/check/poly78.png
echo "all checks passed"
