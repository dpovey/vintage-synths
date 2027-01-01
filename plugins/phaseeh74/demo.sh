# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Phase-Eh74: the plucked string as it is, at 0.5 Hz with COLOR off and on, and at 3 Hz; then the three chords as they are, and at 0.15 Hz with COLOR off and on. The website cuts it into equal parts
stone() { host Phase-Eh74 aufx:Pe74 set Rate=$2 set Color=$3 feed $1 run ${5:-6.6} wav $W/$4.wav; }
stone target/sounds/guitar.wav 0.370 0 stone1
stone target/sounds/guitar.wav 0.370 1 stone2
stone target/sounds/guitar.wav 0.619 0 stone3
stone $W/saws.wav 0.164 0 stone4
stone $W/saws.wav 0.164 1 stone5
python3 - $W/stone.wav $W/{string,stone1,stone2,stone3,chords,stone4,stone5}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/stone.wav phaseeh74-settings
# the guitar, at 0.5 Hz with COLOR off
for n in chords lead; do stone demo/guitar-$n.wav 0.370 0 stone-$n 8; done
guitar phaseeh74-guitar $W/stone-{chords,lead}.wav 0
