# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Filter-Sy75: the plucked string as it is; as the pedal starts; with BANDWIDTH up; FREQUENCY turned up slowly with it; and with GAIN all the way up. The website cuts it into equal parts
energizer() { host Filter-Sy75 aufx:Sy75 set Frequency=$3 set Bandwidth=$4 set Gain=$5 set Volume=$6 feed $1 run ${7:-6.6} wav $W/$2.wav; }
energizer target/sounds/guitar.wav energizer0 0.5 0.5 0.5 0.8
energizer target/sounds/guitar.wav energizer1 0.5 0.95 0.4 0.7
energizer target/sounds/guitar.wav energizer3 0.5 0.95 1 0.42
up=(); for i in {0..131}; do up+=(set Frequency=$(( i / 131. )) run .05); done
host Filter-Sy75 aufx:Sy75 set Bandwidth=0.95 set Gain=0.4 set Volume=0.7 feed target/sounds/guitar.wav $up wav $W/energizer2.wav
python3 - $W/energizer.wav $W/{string,energizer0,energizer1,energizer2,energizer3}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/energizer.wav filtersy75-settings
# the guitar: the chords as the pedal starts, before a clean amplifier; the lead with a narrow peak and GAIN up, before an overdriven one
energizer demo/guitar-chords.wav energizer-chords 0.5 0.5 0.5 0.78 8
energizer demo/guitar-lead.wav energizer-lead 0.6 0.9 0.8 0.6 8
guitar filtersy75-guitar $W/energizer-{chords,lead}.wav 0
