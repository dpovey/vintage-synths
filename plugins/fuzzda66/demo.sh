# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Fuzz-Da66: the plucked string as it is, and through each circuit; then the first with the guitar's volume down to a third. The website cuts it into equal parts
face() { host Fuzz-Da66 aufx:Fd66 set Circuit=$2 set Fuzz=$3 set Guitar=$4 set Volume=$5 feed $1 run ${7:-6.6} wav $W/$6.wav; }
face target/sounds/guitar.wav 0 1 1 0.8 face0
face target/sounds/guitar.wav 1 1 1 0.8 face1
face target/sounds/guitar.wav 2 1 1 0.7 face2
face target/sounds/guitar.wav 3 1 1 0.73 face3
face target/sounds/guitar.wav 0 1 0.35 0.9 face4
python3 - $W/face.wav $W/{string,face0,face1,face2,face3,face4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/face.wav fuzzda66-settings
# the guitar: the chords with its volume down before a clean amplifier, the lead before an overdriven one; then the booster the same way
face demo/guitar-chords.wav 0 1 0.4 0.9 face-chords 8
face demo/guitar-lead.wav 0 1 1 0.75 face-lead 8
guitar fuzzda66-guitar $W/face-{chords,lead}.wav 0
face demo/guitar-chords.wav 3 1 1 0.66 boost-chords 8
face demo/guitar-lead.wav 3 1 1 0.66 boost-lead 8
guitar fuzzda66-booster $W/boost-{chords,lead}.wav 0
