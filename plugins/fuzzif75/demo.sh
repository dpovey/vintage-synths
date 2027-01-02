# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Fuzz-If75: the plucked string as it is; as the pedal starts; with HARMONICS at half; without the diodes; with the usual values. The website cuts it into equal parts
percolator() { host Fuzz-If75 aufx:Fi75 set Harmonics=$2 set Diodes=$3 set Values=$4 set Balance=$5 feed $1 run ${7:-6.6} wav $W/$6.wav; }
percolator target/sounds/guitar.wav 1 1 0 0.7 percolator0
percolator target/sounds/guitar.wav 0.5 1 0 0.8 percolator1
percolator target/sounds/guitar.wav 1 0 0 0.7 percolator2
percolator target/sounds/guitar.wav 1 1 1 0.6 percolator3
python3 - $W/percolator.wav $W/{string,percolator0,percolator1,percolator2,percolator3}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/percolator.wav fuzzif75-settings
# the guitar: the chords with HARMONICS low, before a clean amplifier; the lead as the pedal starts, before an overdriven one
percolator demo/guitar-chords.wav 0.4 1 0 0.75 percolator-chords 8
percolator demo/guitar-lead.wav 1 1 0 0.7 percolator-lead 8
guitar fuzzif75-guitar $W/percolator-{chords,lead}.wav 0
