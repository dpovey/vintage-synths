# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Fuzz-Se73: the plucked string as it is; as the pedal starts; with FUZZ at 0; without the scoop; and straight in as a line. The website cuts it into equal parts
scoop() { host Fuzz-Se73 aufx:Fs73 set Fuzz=$2 set Scoop=$3 set Guitar=$4 set Pickup=$5 set Volume=$6 feed $1 run ${8:-6.6} wav $W/$7.wav; }
scoop target/sounds/guitar.wav 1 1 1 1 0.77 scoop0
scoop target/sounds/guitar.wav 0 1 1 1 0.85 scoop1
scoop target/sounds/guitar.wav 1 0 1 1 0.51 scoop2
scoop target/sounds/guitar.wav 1 1 1 0 0.42 scoop3
python3 - $W/scoop.wav $W/{string,scoop0,scoop1,scoop2,scoop3}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/scoop.wav fuzzse73-settings
# the guitar: the chords before a clean amplifier, the lead before an overdriven one
scoop demo/guitar-chords.wav 1 1 0.6 1 1 scoop-chords 8
scoop demo/guitar-lead.wav 1 1 1 1 0.7 scoop-lead 8
guitar fuzzse73-guitar $W/scoop-{chords,lead}.wav 0
