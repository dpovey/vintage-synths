# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Flange-Eh78: the plucked string as it is, with a slow sweep, a quick and narrow one, and none; then the three chords as they are, and with a slow sweep and much COLOR. The website cuts it into equal parts
flange() { host Flange-Eh78 aufx:Fl78 set Rate=$2 set Range=$3 set Color=$4 set Mode=$5 feed $1 run ${7:-6.6} wav $W/$6.wav; }
flange target/sounds/guitar.wav 0.4 0.8 0.6 0 flange1
flange target/sounds/guitar.wav 0.9 0.3 0.4 0 flange2
flange target/sounds/guitar.wav 0.4 0.15 0.8 1 flange3
flange $W/saws.wav 0.3 0.9 0.9 0 flange4
python3 - $W/flange.wav $W/{string,flange1,flange2,flange3,chords,flange4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/flange.wav flangeeh78-settings
# the guitar: a slow and wide sweep under the chords, more COLOR for the lead
flange demo/guitar-chords.wav 0.4 0.8 0.6 0 flange-chords 8
flange demo/guitar-lead.wav 0.4 0.8 0.8 0 flange-lead 8
guitar flangeeh78-guitar $W/flange-{chords,lead}.wav 0
