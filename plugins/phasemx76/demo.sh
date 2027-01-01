# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Phase-Mx76: the plucked string as it is, and at 0.5 Hz with INTENSITY at 1 to 4; then the three chords as they are, and at 0.15 Hz with 1 and 2. The website cuts it into equal parts
hundred() { host Phase-Mx76 aufx:Pm76 set Speed=$2 set Intensity=$3 feed $1 run ${5:-6.6} wav $W/$4.wav; }
for i in 0 1 2 3; do hundred target/sounds/guitar.wav 0.369 $i hundred$i; done
hundred $W/saws.wav 0.190 0 hundred4
hundred $W/saws.wav 0.190 1 hundred5
python3 - $W/hundred.wav $W/{string,hundred0,hundred1,hundred2,hundred3,chords,hundred4,hundred5}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/hundred.wav phasemx76-settings
# the guitar, at 0.5 Hz with INTENSITY at 1
for n in chords lead; do hundred demo/guitar-$n.wav 0.369 0 hundred-$n 8; done
guitar phasemx76-guitar $W/hundred-{chords,lead}.wav 0
