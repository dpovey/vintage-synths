# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Phase-Mu75: the plucked string as it is, through A alone, and through both in a row; then the three chords as they are, in a row with FEEDBACK up, and side by side with the second turned round.
# The website cuts it into equal parts
twofold() { local f=$1 w=$2; shift 2; host Phase-Mu75 aufx:Pu75 $@ feed $f run 6.6 wav $W/$w.wav; }
twofold target/sounds/guitar.wav twofold1 set 'Phasor B=0' set 'Rate 1=0.3'
twofold target/sounds/guitar.wav twofold2 set 'Rate 1=0.3'
twofold $W/saws.wav twofold3 set 'Rate 1=0.25' set 'Feedback A=0.8' set 'Feedback B=0.8'
twofold $W/saws.wav twofold4 set 'Rate 1=0.25' set 'Input B=0' set 'Sweep Sync=1'
python3 - $W/twofold.wav $W/{string,twofold1,twofold2,chords,twofold3,twofold4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/twofold.wav phasemu75-settings
# the guitar: in a row, with the sweep slow
for n in chords lead; do twofold demo/guitar-$n.wav twofold-$n set 'Rate 1=0.27' run 1.4; done
guitar phasemu75-guitar $W/twofold-{chords,lead}.wav 0
