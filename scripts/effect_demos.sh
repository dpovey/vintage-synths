#!/bin/zsh
# Render the effects', the vocoders' and Mono-K78 Insert's demos into demo/, offline, after scripts/check.sh has built the bundles. The notes and patches are our own.
#   scripts/effect_demos.sh [wahdu82 ...]     default: all of them, and the effects that every synth has. A plug-in's are in plugins/ID/demo.sh
set -euo pipefail
cd "${0:A:h}/.."
W=target/check/demos; mkdir -p $W
host() { local n=$1 s=$2; shift 2; target/auhost "target/bundle/$n.component/Contents/MacOS/$n" $s "$@" | { grep '^run' || true; }; }
# row OUT.wav SECONDS FILE...: one after another in stereo, each as long as that. A mono one, such as demo/talke77-voice.wav, goes to both sides
row() { python3 - $@ <<'P'
import array, sys, wave
n = int(float(sys.argv[2]) * 48000)
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[3:]:
        r = wave.open(f); x = array.array("h", r.readframes(n))
        assert r.getframerate() == 48000 and r.getsampwidth() == 2, f
        if r.getnchannels() == 1: x = array.array("h", (v for v in x for _ in "LR"))
        w.writeframes(x.tobytes().ljust(n * 4, b"\0"))
P
}
keep() { afconvert -f m4af -d aac -b 192000 $1 demo/$2.m4a; }   # why not WAV: scripts/demo.py

if (( ! $# )); then
# The compressor every synth has: Digi-Y83's bass with soft and hard notes in turn, without it and then with it, about as loud
uneven() { local n; for n in 21:70:.4 21:18:.4 2d:30:.2 2b:7f:.2 28:20:.4 28:78:.4 26:28:.4 26:70:.4 24:18:.4 28:7f:.8; do
  print -r -- midi 90 ${${(s.:.)n}[1]} ${${(s.:.)n}[2]} run ${${(s.:.)n}[3]} midi 80 ${${(s.:.)n}[1]} 0; done; }
host Digi-Y83 Dg83 ctl '{"cmd":"patch","name":"Finger Bass"}' run .1 ${=$(uneven)} ${=$(uneven)} run 1 \
  set 'FX Compressor=1' set 'FX Compressor Threshold=0.15' set 'FX Compressor Ratio=0.8' set 'FX Compressor Level=0.81' ${=$(uneven)} ${=$(uneven)} run 1 wav $W/comp.wav
keep $W/comp.wav effects-compressor

# Echo in the song's tempo: an arpeggio at 104 bpm with a free time of 350 ms, then with a dotted eighth, which stays in time when the song goes
# to 84 halfway
chord() { local n; for n in 34 3b 40 43; do print -r -- midi $1 $n $2; done; }
host Quad-R78 Qu78 ctl '{"cmd":"patch","name":"Dotted Lanterns"}' set 'FX Echo Note=0' set 'FX Echo Time=0.523' tempo 104 play 0 run .1 \
  ${=$(chord 90 60)} run 6.9 ${=$(chord 80 0)} run 1.5 \
  set 'FX Echo Note=8' ${=$(chord 90 60)} run 6.9 tempo 84 run 7 ${=$(chord 80 0)} run 2 wav $W/echo.wav
keep $W/echo.wav effects-tempo-echo
fi

# What several of them hear. The same three chords from two saws of Poly-S78, all voices alike and in the middle, and from String-A74 without its own ensemble
chords() { local c n; for c in 32:39:3d:41 2e:3a:3d:41 33:3a:3f:43; do
  for n in ${(s.:.)c}; do print -r -- midi 90 $n 60; done; print -r -- run 1.4
  for n in ${(s.:.)c}; do print -r -- midi 80 $n 0; done; print -r -- run .05; done; }
saws='{"cmd":"patch","name":"Saws","values":{"b_fine":0,"b_freq":-12,"cutoff":0.62,"resonance":0.1,"env_amt":0.15,"attack":0.02,"release":0.25,"sustain":1,"vintage":0,"spread":0,"volume":0.7}}'
host Poly-S78 Po78 ctl $saws run .1 ${=$(chords)} run .7 wav $W/saws.wav
host String-A74 St74 ctl '{"cmd":"patch","name":"Bare Dividers"}' set Volume=0.5 run .1 ${=$(chords)} run .7 wav $W/strings.wav
# the plucked string of target/sounds, and the saws, both as they are for 6.6 s
python3 -c 'import sys; sys.path.insert(0, "scripts"); from sounds import sound; sound("guitar")'
host Chorus-R82 aufx:Ch82 set Chorus=0 feed target/sounds/guitar.wav run 6.6 wav $W/string.wav
host Chorus-R82 aufx:Ch82 set Chorus=0 feed $W/saws.wav run 6.6 wav $W/chords.wav

# A real guitar for the pedals: demo/guitar-chords.wav stays clean, demo/guitar-lead.wav is overdriven, each without the pedal and then with it. The amplifier (scripts/guitar.py) comes after
# the pedal. guitar NAME CHORDS LEAD DB: the pedal's two sounds, and by how much its Level took them down, which the amplifier gives back
guitar() { local n=$1 k p=(); shift
  for k in demo/guitar-chords.wav:0 $1:$3; do p+=($W/$n-clean${#p}.wav); uv run -q scripts/guitar.py amp ${k%:*} $p[-1] --gain $(( 2 + ${k##*:} )); done
  for k in demo/guitar-lead.wav:0 $2:$3; do p+=($W/$n-driven${#p}.wav); uv run -q scripts/guitar.py amp ${k%:*} $p[-1] --drive $(( 19 + ${k##*:} )) --gain -6; done
  python3 - $W/$n.wav $p <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(8 * 48000).ljust(8 * 48000 * 4, b"\0"))
P
  keep $W/$n.wav $n; }

todo=(plugins/*/demo.sh); (( ! $# )) || todo=(plugins/${^@}/demo.sh)
for f in $todo; do ( source $f ); done
