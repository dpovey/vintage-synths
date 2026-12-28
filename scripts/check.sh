#!/bin/zsh
# Everything that can be checked without Logic, a keyboard or ears. Opens a test window for a few seconds; no sound.
set -euo pipefail
cd "${0:A:h}/.."
mkdir -p target/check
cargo test -q -j 6 -p synth-dsp -p synth-surface -p synth-panel -p mono82 2>&1 | grep -E '^test |test result|panicked|error' || true
cargo test -q -j 6 -p synth-dsp -p synth-surface -p synth-panel -p mono82 >/dev/null 2>&1
if cargo tree -p mono82 -e normal --prefix none -f '{p} {l}' | grep -vE 'LGPL.* OR |MIT' | grep GPL; then echo "GPL code in the plug-in" >&2; exit 1; fi
clang -O2 -fobjc-arc -framework AppKit -framework AudioToolbox -framework AudioUnit -framework CoreAudioKit scripts/auhost.m -o target/auhost
scripts/bundle.sh mono82 2>&1 | tail -1
host() { target/auhost target/bundle/Mono-82.component/Contents/MacOS/Mono-82 Mo82 "$@" | grep -v clap-wrapper; }
expect() { local want="$1"; shift; local got; got=$(host "$@" | grep ' = ' | tail -1); [[ "$got" == ${~want} ]] && echo "ok   $want" || { echo "FAIL wanted $want, got $got"; exit 1; }; }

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
echo "all checks passed"
