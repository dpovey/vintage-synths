# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Wah-Du82: the plucked string as it is, with the pedal rocked slowly, rocked twice a second, and left at 45 %; then the three chords as they are and rocked slowly. The website cuts it into equal parts
rock() { python3 -c 'import math, sys
turn, low, high = map(float, sys.argv[1:])
for i in range(375): print("set", f"Pedal={low + (high - low) * (0.5 - 0.5 * math.cos(2 * math.pi * i * 1024 / 48000 / turn)):.3f}", "run", ".021")' $@; }   # the host runs whole blocks of 1024
host Wah-Du82 aufx:Wd82 set Pedal=0 set Level=0.67 feed target/sounds/guitar.wav ${=$(rock 3.3 0 1)} wav $W/wah1.wav >/dev/null
host Wah-Du82 aufx:Wd82 set Pedal=0.1 set Level=0.67 feed target/sounds/guitar.wav ${=$(rock .5 .1 .8)} wav $W/wah2.wav >/dev/null
host Wah-Du82 aufx:Wd82 set Pedal=0.45 set Level=0.67 feed target/sounds/guitar.wav run 6.6 wav $W/wah3.wav
host Wah-Du82 aufx:Wd82 set Pedal=0 set Level=0.67 feed $W/saws.wav ${=$(rock 3.3 0 1)} wav $W/wah4.wav >/dev/null
python3 - $W/wah.wav $W/{string,wah1,wah2,wah3,chords,wah4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]:
        r = wave.open(f); w.writeframes(r.readframes(int(6.6 * 48000)).ljust(int(6.6 * 48000) * 4, b"\0"))
P
keep $W/wah.wav wahdu82-foot
# the guitar: the foot goes down and up once a beat under the chords, and once in two beats under the lead
host Wah-Du82 aufx:Wd82 set Pedal=0 set Level=0.6 feed demo/guitar-chords.wav ${=$(rock .667 0 .9)} wav $W/wah-chords.wav >/dev/null
host Wah-Du82 aufx:Wd82 set Pedal=0.1 set Level=0.6 feed demo/guitar-lead.wav ${=$(rock 1.091 .1 1)} wav $W/wah-lead.wav >/dev/null
guitar wahdu82-guitar $W/wah-{chords,lead}.wav 6
