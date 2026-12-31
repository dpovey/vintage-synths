# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Mono-K78 Insert: a plucked string as it is, then with each patch that hears it; and a drum pattern the same way. Both sounds are calculated
python3 scripts/demo.py $W patches/monok78/house/{second-player,opened-by-hand,floor-below,struck-by-drums}.json > /dev/null
for s in guitar drums; do host Chorus-R82 aufx:Ch82 set Chorus=0 feed target/sounds/$s.wav run ${${s/guitar/6.6}/drums/4.6} wav $W/$s.wav; done
python3 - $W/external.wav $W/{guitar,monok78-second-player,monok78-opened-by-hand,monok78-floor-below,drums,monok78-struck-by-drums}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/external.wav monok78-external
