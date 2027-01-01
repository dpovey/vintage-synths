# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Fuzz-Eh70: the plucked string as it is, and through each version, with SUSTAIN at half; then the three chords as they are, and with SUSTAIN at 0. The website cuts it into equal parts
fuzz() { host Fuzz-Eh70 aufx:Fz70 set Version=$2 set Sustain=$3 set Tone=$4 set Volume=$5 feed $1 run ${7:-6.6} wav $W/$6.wav; }
fuzz target/sounds/guitar.wav 0 0.5 0.5 0.15 fuzz0
fuzz target/sounds/guitar.wav 1 0.5 0.5 0.3 fuzz1
fuzz target/sounds/guitar.wav 2 0.5 0.5 0.3 fuzz2
fuzz target/sounds/guitar.wav 3 0.5 0.5 0.2 fuzz3
fuzz $W/saws.wav 1 0 0.5 0.4 fuzz4
python3 - $W/fuzz.wav $W/{string,fuzz0,fuzz1,fuzz2,fuzz3,chords,fuzz4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/fuzz.wav fuzzeh70-settings
# the guitar: the chords before a clean amplifier, the lead before an overdriven one
fuzz demo/guitar-chords.wav 1 0.2 0.5 0.3 fuzz-chords 8
fuzz demo/guitar-lead.wav 1 0.6 0.5 0.2 fuzz-lead 8
guitar fuzzeh70-guitar $W/fuzz-{chords,lead}.wav 0
