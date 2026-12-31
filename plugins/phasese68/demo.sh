# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Phase-Se68: the plucked string of target/sounds as it is, in CHORUS at 1.3 Hz and in VIBRATO at 4.5 Hz; then the three chords as they are, and in CHORUS at its slowest. The website cuts it into equal parts
host Phase-Se68 aufx:Ps68 set Intensity=0.85 set Speed=0.253 feed target/sounds/guitar.wav run 6.6 wav $W/throb1.wav
host Phase-Se68 aufx:Ps68 set Mode=1 set Intensity=0.7 set Speed=0.734 feed target/sounds/guitar.wav run 6.6 wav $W/throb2.wav
host Phase-Se68 aufx:Ps68 set Intensity=1 set Speed=0 feed $W/saws.wav run 6.6 wav $W/throb3.wav
python3 - $W/throb.wav $W/{string,throb1,throb2,chords,throb3}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/throb.wav phasese68-settings
# the guitar, in CHORUS at 1.3 Hz
for n in chords lead; do host Phase-Se68 aufx:Ps68 set Intensity=0.85 set Speed=0.253 feed demo/guitar-$n.wav run 8 wav $W/throb-$n.wav; done
guitar phasese68-guitar $W/throb-{chords,lead}.wav 0
