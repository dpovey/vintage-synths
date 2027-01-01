# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Echo-Bo81: the plucked string as it is, with a few echoes 250 ms apart, with one quick one, and with many 120 ms apart; then the three chords as they are and with a few long echoes.
# The website cuts it into equal parts
short() { local f=$1 w=$2; shift 2; host Echo-Bo81 aufx:Eb81 "$@" feed $f run 6.6 wav $W/$w.wav; }
# turns of REPEAT RATE: what the panel shows as 250, 90, 120, 280 and 50 ms
typeset -A turns=(250 .3587 90 .8899 120 .8276 280 .1601 50 .9567)
ms() { print -r -- "Repeat Rate=$turns[$1]"; }
short target/sounds/guitar.wav echobo1 set "$(ms 250)" set Echo=0.8 set Intensity=0.4
short target/sounds/guitar.wav echobo2 set "$(ms 90)" set Echo=1 set Intensity=0
short target/sounds/guitar.wav echobo3 set "$(ms 120)" set Echo=0.8 set Intensity=0.5
short $W/saws.wav echobo4 set "$(ms 280)" set Echo=0.8 set Intensity=0.4
python3 - $W/echobo.wav $W/{string,echobo1,echobo2,echobo3,chords,echobo4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/echobo.wav echobo81-settings
# played: the echoes run away by themselves, REPEAT RATE slides up and down while they do, and INTENSITY lets them die
host Echo-Bo81 aufx:Eb81 set Echo=0.5 set "$(ms 250)" set Intensity=0.4 feed target/sounds/guitar.wav run 2.5 set Intensity=1 run 4 \
  set "$(ms 90)" run 3 set "$(ms 280)" run 3 set "$(ms 250)" set Intensity=0.2 run 1.5 wav $W/bo-away.wav
keep $W/bo-away.wav echobo81-runaway
# the guitar: before the amplifier, as on the floor. Echoes under the chords; for the lead a shorter one
host Echo-Bo81 aufx:Eb81 set "$(ms 250)" set Echo=0.7 set Intensity=0.4 feed demo/guitar-chords.wav run 8 wav $W/echobo-chords.wav
host Echo-Bo81 aufx:Eb81 set "$(ms 280)" set Echo=0.8 set Intensity=0.4 feed demo/guitar-lead.wav run 8 wav $W/echobo-lead.wav
guitar echobo81-guitar $W/echobo-{chords,lead}.wav 0
