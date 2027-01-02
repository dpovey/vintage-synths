# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Flange-An79: the plucked string as it is, with the whole sweep in 7 seconds at EVEN and at ODD, and with the sweep stopped; then the three chords as they are, with the whole sweep and much ENHANCE, and as the
# original's manual sets a chorus. The website cuts it into equal parts
wide() { host Flange-An79 aufx:Fa79 set Manual=$2 set Range=$3 set Speed=$4 set Enhance=$5 set Harmonics=$6 feed $1 run ${8:-6.6} wav $W/$7.wav; }
wide target/sounds/guitar.wav .5 1 .222 .6 0 wide0
wide target/sounds/guitar.wav .5 1 .222 .6 1 wide1
wide target/sounds/guitar.wav .6 0 .222 .7 0 wide2
wide $W/saws.wav .5 1 .222 .8 0 wide3
wide $W/saws.wav .37 .37 .4 0 1 wide4
python3 - $W/wide.wav $W/{string,wide0,wide1,wide2,chords,wide3,wide4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/wide.wav flangean79-settings
# the guitar: the whole sweep once in 5 seconds, with more ENHANCE for the lead
wide demo/guitar-chords.wav .5 1 .252 .5 0 wide-chords 8
wide demo/guitar-lead.wav .5 1 .252 .7 0 wide-lead 8
guitar flangean79-guitar $W/wide-{chords,lead}.wav 0
