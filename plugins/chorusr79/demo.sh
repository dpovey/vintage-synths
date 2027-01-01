# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Chorus-R79: three chords as they are, with each button, and with 2 and 4 together. The website cuts it into equal parts
chorus() { host Chorus-R79 aufx:Cd79 set Mode=$2 feed $1 run ${4:-6.6} wav $W/$3.wav; }
join() { local n=$1; shift; python3 - $W/$n.wav $@ <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
  keep $W/$n.wav $n; }
C=(); for M in 0 1 2 4 8 10; do chorus $W/saws.wav $M chorusd$M; C+=($W/chorusd$M.wav); done
join chorusr79-settings $C
# the guitar: a studio unit comes after the amplifier, so the sound stays stereo. The third button for clean chords, and the fourth for an overdriven lead, each without it first
uv run -q scripts/guitar.py amp demo/guitar-chords.wav $W/chorusd-clean.wav --gain 2
uv run -q scripts/guitar.py amp demo/guitar-lead.wav $W/chorusd-driven.wav --drive 19 --gain -6
C=(); for k in clean:0 clean:4 driven:0 driven:8; do chorus $W/chorusd-${k%:*}.wav ${k#*:} chorusd-${k/:/} 8; C+=($W/chorusd-${k/:/}.wav); done
join chorusr79-guitar $C
