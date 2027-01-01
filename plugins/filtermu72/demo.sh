# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Filter-Mu72: the plucked string as it is, then in BP, LP and HP with DRIVE UP, and in LP with DRIVE DOWN; then the three chords as they are and in BP. The website cuts it into equal parts
touched() { local f=$1 w=$2; shift 2; host Filter-Mu72 aufx:Fu72 $@ feed $f run 6.6 wav $W/$w.wav; }
touched target/sounds/guitar.wav touched0 set Mode=1 set Gain=0.5 set Level=0.73
touched target/sounds/guitar.wav touched1 set Mode=0 set Gain=0.5 set Level=0.65
touched target/sounds/guitar.wav touched2 set Mode=2 set Gain=0.5 set Level=0.7
touched target/sounds/guitar.wav touched3 set Mode=0 set Gain=0.5 set Drive=0
touched $W/saws.wav touched4 set Mode=1 set Gain=0.65 set Level=0.78
python3 - $W/touched.wav $W/{string,touched0,touched1,touched2,touched3,chords,touched4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/touched.wav filtermu72-settings
# the guitar: LP under the chords, BP for the lead
touched demo/guitar-chords.wav touched-chords set Mode=0 set Gain=0.5 set Level=0.7 run 1.4
touched demo/guitar-lead.wav touched-lead set Mode=1 set Gain=0.5 set Level=0.68 run 1.4
guitar filtermu72-guitar $W/touched-{chords,lead}.wav 0
