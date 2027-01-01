# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Echo-R77: the plucked string as it is, with one repeat after 317 ms, with about six 288 ms apart, and with all three heads; then the three chords as they are, with the chorus,
# and with the chorus and the spring. The website cuts it into equal parts
tape() { local f=$1 w=$2; shift 2; host Echo-R77 aufx:Er77 $@ feed $f run 6.6 wav $W/$w.wav; }
ms() { print -r -- "Repeat Time=$(( ($1 - 210) / 510. ))"; }
tape target/sounds/guitar.wav tape1 set "$(ms 317)" set 'Single Delay=1'
tape target/sounds/guitar.wav tape2 set "$(ms 288)" set Intensity=0.45
tape target/sounds/guitar.wav tape3 set "$(ms 480)" set Intensity=0.3 set Mode=5
tape $W/saws.wav tape4 set Echo=0 set Chorus=1
tape $W/saws.wav tape5 set Chorus=1 set Outputs=1 set Intensity=0.3 set 'Reverb Volume=0.6'
parts() { python3 - $@ <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
}
parts $W/tape.wav $W/{string,tape1,tape2,tape3,chords,tape4,tape5}.wav
keep $W/tape.wav echor77-settings
# the machine played: the string's echoes run away by themselves, REPEAT TIME slides up and down while they do, and INTENSITY lets them die
host Echo-R77 aufx:Er77 set Input=0.55 set "$(ms 300)" set Intensity=0.4 set 'Echo Volume=0.45' feed target/sounds/guitar.wav run 2.5 set Intensity=0.75 run 4 \
  set "$(ms 600)" run 4 set "$(ms 220)" run 4 set Intensity=0.2 run 3.5 wav $W/machine.wav
keep $W/machine.wav echor77-runaway
