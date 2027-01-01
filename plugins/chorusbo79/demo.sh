# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Chorus-Bo79: the plucked string as it is, with a slow and deep chorus, with both knobs in the middle, and with a fast one; then the three chords as they are, and with the slow one. The website
# cuts it into equal parts
# RATE as the panel shows it: 0.5, 1.9 and 3 Hz
chorus() { host Chorus-Bo79 aufx:Cb79 set Rate=$2 set Depth=$3 feed $1 run ${5:-6.6} wav $W/$4.wav; }
chorus target/sounds/guitar.wav .06 .8 chorusce1
chorus target/sounds/guitar.wav .5 .5 chorusce2
chorus target/sounds/guitar.wav .82 .6 chorusce3
chorus $W/saws.wav .06 .8 chorusce4
python3 - $W/chorusce.wav $W/{string,chorusce1,chorusce2,chorusce3,chords,chorusce4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/chorusce.wav chorusbo79-settings
# the guitar: before the amplifier, as on the floor. Slow and deep under the chords; for the lead both knobs in the middle
chorus demo/guitar-chords.wav .06 .8 chorusce-chords 8
chorus demo/guitar-lead.wav .5 .5 chorusce-lead 8
guitar chorusbo79-guitar $W/chorusce-{chords,lead}.wav 0
