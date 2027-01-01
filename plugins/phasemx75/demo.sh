# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Phase-Mx75: the plucked string as it is, at 0.6 Hz and at 4; then the three chords as they are, at 0.2 Hz and at 0.6. The website cuts it into equal parts
milder() { host Phase-Mx75 aufx:Pm75 set Speed=$2 feed $1 run ${4:-6.6} wav $W/$3.wav; }
milder target/sounds/guitar.wav 0.392 milder1
milder target/sounds/guitar.wav 0.797 milder2
milder $W/saws.wav 0.200 milder3
milder $W/saws.wav 0.392 milder4
python3 - $W/milder.wav $W/{string,milder1,milder2,chords,milder3,milder4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/milder.wav phasemx75-settings
# the guitar, at 0.6 Hz
for n in chords lead; do milder demo/guitar-$n.wav 0.392 milder-$n 8; done
guitar phasemx75-guitar $W/milder-{chords,lead}.wav 0
