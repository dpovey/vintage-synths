# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Chorus-R79: three chords as they are, with each button, and with 2 and 4 together. The website cuts it into equal parts
chorus() { host Chorus-R79 aufx:Cd79 set Mode=$2 feed $1 run ${4:-6.6} wav $W/$3.wav; }
C=(); for M in 0 1 2 4 8 10; do chorus $W/saws.wav $M chorusd$M; C+=($W/chorusd$M.wav); done
python3 - $W/chorusd.wav $C <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/chorusd.wav chorusr79-settings
# the guitar: the third button under the chords, and the fourth for the lead
chorus demo/guitar-chords.wav 4 chorusd-chords 8
chorus demo/guitar-lead.wav 8 chorusd-lead 8
guitar chorusr79-guitar $W/chorusd-{chords,lead}.wav 0
