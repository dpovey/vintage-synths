# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Fuzz-Ty75: the plucked string as it is; as the pedal starts; without the second diode; with BOOST all the way up; and that with the guitar's volume down. The website cuts it into equal parts
octave() { host Fuzz-Ty75 aufx:Ft75 set Circuit=${9:-0} set Boost=$2 set Guitar=$3 set Tone=$4 set Octave=$5 set Volume=$6 feed $1 run ${8:-6.6} wav $W/$7.wav; }
octave target/sounds/guitar.wav 0.2 1 1 1 0.8 octave0
octave target/sounds/guitar.wav 0.2 1 1 0 0.8 octave1
octave target/sounds/guitar.wav 1 1 1 1 0.7 octave2
octave target/sounds/guitar.wav 1 0.3 1 1 0.8 octave3
python3 - $W/octave.wav $W/{string,octave0,octave1,octave2,octave3}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/octave.wav fuzzty75-settings
# the guitar: the chords softly, with its volume down, before a clean amplifier; the lead with its tone down before an overdriven one
octave demo/guitar-chords.wav 0.2 0.6 1 1 0.9 octave-chords 8
octave demo/guitar-lead.wav 0.2 1 0 1 0.8 octave-lead 8
guitar fuzzty75-guitar $W/octave-{chords,lead}.wav 0
# the older pedal: the plucked string and the lead, each with both, at the same knobs
for c in 0 1; do octave target/sounds/guitar.wav 0.2 1 1 1 0.8 older-string$c 6.6 $c; octave demo/guitar-lead.wav 0.2 1 0 1 0.8 older-lead$c 6.6 $c; done
python3 - $W/older.wav $W/older-{string,lead}{0,1}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/older.wav fuzzty75-older
