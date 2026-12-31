# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Drive-Ib79: the plucked string as it is, with DRIVE at 30 and 100 %, and at 60 % through the 1982 and the Uneven version; then the three chords as they are, and with DRIVE at 20 %. The website cuts it into equal parts
over() { host Drive-Ib79 aufx:Di79 set Version=$2 set Drive=$3 set Tone=$4 set Level=$5 feed $1 run ${7:-6.6} wav $W/$6.wav; }
over target/sounds/guitar.wav 0 0.3 0.5 0.7 over0
over target/sounds/guitar.wav 0 1 0.5 0.7 over1
over target/sounds/guitar.wav 1 0.6 0.5 0.7 over2
over target/sounds/guitar.wav 2 0.6 0.5 0.7 over3
over $W/saws.wav 0 0.2 0.5 0.7 over4
python3 - $W/over.wav $W/{string,over0,over1,over2,over3,chords,over4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/over.wav driveib79-settings
# the guitar: the chords before a clean amplifier, the lead before an overdriven one
over demo/guitar-chords.wav 0 0.4 0.5 0.42 over-chords 8
over demo/guitar-lead.wav 0 0.7 0.6 0.45 over-lead 8
guitar driveib79-guitar $W/over-{chords,lead}.wav 0
