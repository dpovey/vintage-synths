# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Echo-Eh78: the plucked string as it is, with a few echoes 350 ms apart, with many quick ones, and with the chorus on long echoes; then the three chords as they are, with the vibrato
# alone, and with a short echo and the chorus. The website cuts it into equal parts
memory() { local f=$1 w=$2; shift 2; host Echo-Eh78 aufx:Ee78 "$@" feed $f run 6.6 wav $W/$w.wav; }
ms() { print -r -- "Delay=$(( ($1 - 40) / 480. ))"; }
memory target/sounds/guitar.wav echoeh1 set "$(ms 350)" set Feedback=0.65
memory target/sounds/guitar.wav echoeh2 set "$(ms 120)" set Feedback=0.85 set Blend=0.45
memory target/sounds/guitar.wav echoeh3 set "$(ms 480)" set Feedback=0.75 set Depth=0.6
memory $W/saws.wav echoeh4 set "$(ms 40)" set Feedback=0 set Blend=1 set Depth=0.8 set 'Chorus / Vibrato=1'
memory $W/saws.wav echoeh5 set "$(ms 60)" set Feedback=0.5 set Depth=0.8
python3 - $W/echoeh.wav $W/{string,echoeh1,echoeh2,echoeh3,chords,echoeh4,echoeh5}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/echoeh.wav echoeh78-settings
# played: the echoes run away by themselves, DELAY slides up and down while they do, and FEEDBACK lets them die
host Echo-Eh78 aufx:Ee78 set Level=0.394 set Blend=0.27 set "$(ms 300)" set Feedback=0.6 feed target/sounds/guitar.wav run 2.5 set Feedback=1 run 4 \
  set "$(ms 480)" run 3 set "$(ms 90)" run 3 set "$(ms 300)" set Feedback=0.3 run 3.5 wav $W/machine.wav
# as with the track's fader 7 dB down: a runaway is that much louder than the other demos
python3 - $W/machine.wav $W/machine-soft.wav <<'P'
import sys, wave, array
with wave.open(sys.argv[1]) as r: p, x = r.getparams(), array.array("h", r.readframes(10**9))
with wave.open(sys.argv[2], "wb") as w: w.setparams(p); w.writeframes(array.array("h", (round(.4467 * v) for v in x)).tobytes())
P
keep $W/machine-soft.wav echoeh78-runaway
# the guitar: before the amplifier, as on the floor. Echoes under the chords; for the lead shorter ones
host Echo-Eh78 aufx:Ee78 set Outputs=0 set Blend=0.4 set "$(ms 350)" set Feedback=0.6 set Depth=0.3 feed demo/guitar-chords.wav run 8 wav $W/echoeh-chords.wav
host Echo-Eh78 aufx:Ee78 set Blend=0.35 set "$(ms 420)" set Feedback=0.65 feed demo/guitar-lead.wav run 8 wav $W/echoeh-lead.wav
guitar echoeh78-guitar $W/echoeh-{chords,lead}.wav 0
