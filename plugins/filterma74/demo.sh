# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Filter-Ma74: the plucked string as it is, and with FILTER at three ranges; then the three chords as they are, with SAMPLE/HOLD by its own clock, and in eighths of a song at 120. The website cuts it into equal parts
moving() { local f=$1 w=$2; shift 2; host Filter-Ma74 aufx:Fm74 $@ feed $f run 6.6 wav $W/$w.wav; }
moving target/sounds/guitar.wav moving0 set 'Filter Range=0.1' set Level=0.6
moving target/sounds/guitar.wav moving1 set 'Filter Range=0.3' set Level=0.6
moving target/sounds/guitar.wav moving2 set 'Filter Range=0.6' set Level=0.75
moving $W/saws.wav moving3 set Mode=1 set 'S/H Speed=0.9' set Level=0.6
moving $W/saws.wav moving4 set Mode=1 set 'Song Sync=5' set Level=0.6 tempo 120 play 0
python3 - $W/moving.wav $W/{string,moving0,moving1,moving2,chords,moving3,moving4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/moving.wav filterma74-settings
# the guitar: SAMPLE/HOLD in eighths under the chords, whose tempo is 90; FILTER for the lead
moving demo/guitar-chords.wav moving-chords set Mode=1 set 'Song Sync=5' set Level=0.58 tempo 90 play 0 run 1.4
moving demo/guitar-lead.wav moving-lead set 'Filter Range=0.4' set Level=0.6 run 1.4
guitar filterma74-guitar $W/moving-{chords,lead}.wav 0
