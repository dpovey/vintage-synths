# What scripts/check.sh tries with this plug-in, with its functions
use Sample-F83 Sa83
host midi 90 3c 64 run 1 state
expect 'Sound = 1.0000' open click 166 69 get Sound
expect 'Play = 1.0000' open click 946 69 get Play
expect 'Volume = 1.0000' open pull 380 623 200 0 get Volume
# a file that is dropped on the screen is taken, and is in the project without the file; a damaged one is refused
python3 - <<'PY'
import math, struct, wave
with wave.open("target/check/drop.wav", "wb") as w:
    w.setparams((1, 2, 44100, 0, "NONE", ""))
    w.writeframes(b"".join(struct.pack("<h", int(12000 * math.sin(2 * math.pi * 220 * i / 44100))) for i in range(30000)))
open("target/check/bad.wav", "wb").write(open("target/check/drop.wav", "rb").read()[:30])
PY
names() { grep '^ctl' | tail -1; }
got=$(host open onto target/check/drop.wav run .3 save target/check/samplef83.plist ctl '{"cmd":"sounds"}' | names)
[[ $got == *DROP* ]] && echo "ok   a dropped file is taken" || { echo "FAIL a dropped file: $got"; exit 1; }
rm target/check/drop.wav
[[ $(host load target/check/samplef83.plist run .1 ctl '{"cmd":"sounds"}' | names) == $got ]] && echo "ok   it comes back with the project" || { echo "FAIL the project lost a sound"; exit 1; }
[[ $(host load target/check/samplef83.plist run .1 midi 90 39 64 run .5 run .3 | tail -1) == *'pitch 2'[12]* ]] && echo "ok   at its own pitch" || { echo "FAIL a loaded sound is out of tune"; exit 1; }
got=$(host open onto target/check/bad.wav run .3 ctl '{"cmd":"sounds"}' | names)
[[ $got == *'"ok":true'* && $got != *BAD* ]] && echo "ok   a damaged file is refused" || { echo "FAIL a damaged file was taken"; exit 1; }
# patterns: silent until the song plays, with it and with PLAY; kept by the project
tram='{"cmd":"patch","name":"clockwork tram"}'
[[ $(host ctl $tram run 1 run 1 | tail -1) == *'peak 0.0000'* ]] && echo "ok   a pattern waits for the song" || { echo "FAIL a pattern plays by itself"; exit 1; }
for how in "play 0" "set Play=1"; do
  host ctl $tram run .1 ${=how} run 2 | tail -1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   it plays after $how" || { echo "FAIL no pattern after $how"; exit 1; }
done
text() { grep -o '"notes":"[^"]*"' | tail -1; }
was=$(host ctl $tram run .1 save target/check/samplef83_r.plist ctl '{"cmd":"sequence"}' | text)
[[ $was == *'song A'* && $(host load target/check/samplef83_r.plist run .1 ctl '{"cmd":"sequence"}' | text) == $was ]] && echo "ok   patterns are kept" || { echo "FAIL patterns changed: $was"; exit 1; }
[[ $(host ctl $tram run .1 ctl '{"cmd":"patch","name":"held breath"}' play 0 run 1 run 1 | tail -1) == *'peak 0.0000'* ]] && echo "ok   patterns go with their patch" || { echo "FAIL a pattern outlives its patch"; exit 1; }
# a note drawn with the mouse
got=$(host open click 1130 39 click 500 116 ctl '{"cmd":"sequence"}' | text)
[[ $got == '"notes":"1 1 '* ]] && echo "ok   note: $got" || { echo "FAIL a click drew $got"; exit 1; }
for page in 143 284 425 566 707 848 989 1130; do host open ctl $tram click $page 39 play 0 run 1 shot target/check/samplef83_$page.png; done
