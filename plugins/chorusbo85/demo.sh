# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Chorus-Bo85: the plucked string as it is and with each button; then the three chords as they are, and with the last. The website cuts it into equal parts
chorus() { host Chorus-Bo85 aufx:Cb85 set Mode=$2 feed $1 run ${4:-6.6} wav $W/$3.wav; }
for M in 0 1 2 3; do chorus target/sounds/guitar.wav $M chorusbo$M; done
chorus $W/saws.wav 3 chorusbo4
python3 - $W/chorusbo.wav $W/{string,chorusbo0,chorusbo1,chorusbo2,chorusbo3,chords,chorusbo4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/chorusbo.wav chorusbo85-settings
# the guitar: the second button, which moves most, under the chords, and the fourth for the lead
chorus demo/guitar-chords.wav 1 chorusbo-chords 8
chorus demo/guitar-lead.wav 3 chorusbo-lead 8
guitar chorusbo85-guitar $W/chorusbo-{chords,lead}.wav 0
