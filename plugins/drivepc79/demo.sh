# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Drive-Pc79: the plucked string as it is, with DISTORTION at 10, 40 and 100 %, and at 100 % with the FILTER up; then the three chords as they are, and with a little. The website cuts it into equal parts
drive() { host Drive-Pc79 aufx:Dp79 set Distortion=$2 set Filter=$3 set Volume=$4 feed $1 run ${6:-6.6} wav $W/$5.wav; }
drive target/sounds/guitar.wav 0.1 0.3 0.76 drive1
drive target/sounds/guitar.wav 0.4 0.4 0.62 drive2
drive target/sounds/guitar.wav 1 0.4 0.57 drive3
drive target/sounds/guitar.wav 1 1 0.68 drive4
drive $W/saws.wav 0.1 0.4 0.68 drive5
python3 - $W/drive.wav $W/{string,drive1,drive2,drive3,drive4,chords,drive5}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/drive.wav drivepc79-settings
# the guitar, before an amplifier that stays clean: the chords as they are and with a little, the lead as it is and with a lot
drive demo/guitar-chords.wav 0.15 0.35 0.62 drive-chords 8
drive demo/guitar-lead.wav 0.75 0.4 0.45 drive-lead 8
for k in demo/guitar-chords $W/drive-chords demo/guitar-lead $W/drive-lead; do uv run -q scripts/guitar.py amp $k.wav $W/${k:t}-amp.wav --gain 5; done
python3 - $W/drive-guitar.wav $W/{guitar-chords,drive-chords,guitar-lead,drive-lead}-amp.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(8 * 48000).ljust(8 * 48000 * 4, b"\0"))
P
keep $W/drive-guitar.wav drivepc79-guitar
