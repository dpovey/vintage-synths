# Comp-Ur70: a drum pattern of Drum-R83's as it is, at 4:1, and with all buttons in; then a voice as it is and at 4:1. OUTPUT makes them about as loud. The website cuts it into equal parts
beat() { local n; for n in 24:78:2a:50 2a:30:2a:30 26:70:2a:50 2a:30:24:60 24:70:2a:50 2a:30:26:18 26:78:2a:50 2e:60:24:40; do n=(${(s.:.)n})
  print -r -- midi 99 $n[1] $n[2] midi 99 $n[3] $n[4] run .24; done; }
hold() { local from=$1 to=$2; shift 2; host Comp-Ur70 aufx:Cu70 "$@" feed $from run 5.8 wav $W/$to.wav; }
host Drum-R83 Dr83 run .1 ${=$(beat)} ${=$(beat)} ${=$(beat)} run 1 wav $W/hits.wav
hold $W/hits.wav hold1 set Input=0.5 set Attack=0.3 set Release=0.9 set Output=0.67
hold $W/hits.wav hold2 set Ratio=4 set Input=0.6 set Attack=0.7 set Release=1 set Output=0.53
hold demo/talke77-voice.wav hold3 set Input=0.5 set Attack=0.4 set Release=0.7 set Output=0.746
python3 - $W/holds.wav $W/{hits,hold1,hold2}.wav demo/talke77-voice.wav $W/hold3.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]:
        r = wave.open(f); w.writeframes(r.readframes(int(5.8 * 48000)).ljust(int(5.8 * 48000) * 4, b"\0"))
P
keep $W/holds.wav compur70-settings
