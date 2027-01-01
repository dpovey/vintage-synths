# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Phase-Mx74: the plucked string as it is, at 0.6 Hz as SCRIPT and as BLOCK, and at 4 Hz; then the three chords as they are, and at 0.2 Hz as each. The website cuts it into equal parts
phaser() { host Phase-Mx74 aufx:Pm74 set Speed=$2 set Version=$3 feed $1 run ${5:-6.6} wav $W/$4.wav; }
phaser target/sounds/guitar.wav 0.361 0 phaser1
phaser target/sounds/guitar.wav 0.361 1 phaser2
phaser target/sounds/guitar.wav 0.730 0 phaser3
phaser $W/saws.wav 0.188 0 phaser4
phaser $W/saws.wav 0.188 1 phaser5
python3 - $W/phaser.wav $W/{string,phaser1,phaser2,phaser3,chords,phaser4,phaser5}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/phaser.wav phasemx74-settings
# the guitar, as SCRIPT at 0.6 Hz
for n in chords lead; do phaser demo/guitar-$n.wav 0.361 0 phaser-$n 8; done
guitar phasemx74-guitar $W/phaser-{chords,lead}.wav 0

