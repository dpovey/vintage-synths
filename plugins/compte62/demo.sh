# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Comp-Te62: Digi-Y83's bass with soft and hard notes in turn as it is, in COMPRESS, and hard in LIMIT; then a voice as it is and in COMPRESS. GAIN makes them about as loud. The website cuts it into equal parts
uneven() { local n; for n in 21:70:.4 21:18:.4 2d:30:.2 2b:7f:.2 28:20:.4 28:78:.4 26:28:.4 26:70:.4 24:18:.4 28:7f:.4; do
  print -r -- midi 90 ${${(s.:.)n}[1]} ${${(s.:.)n}[2]} run ${${(s.:.)n}[3]} midi 80 ${${(s.:.)n}[1]} 0; done; }
level() { host Comp-Te62 aufx:Ct62 set 'Peak Reduction'=$2 set Gain=$3 set Mode=$4 feed $1 run 6.6 wav $W/$5.wav; }
host Digi-Y83 Dg83 ctl '{"cmd":"patch","name":"Finger Bass"}' run .1 ${=$(uneven)} ${=$(uneven)} run 1 wav $W/uneven.wav
level $W/uneven.wav 0.3 0.25 0 level1
level $W/uneven.wav 0.5 0.4 1 level2
level demo/talke77-voice.wav 0.35 0.3 0 level3
python3 - $W/levels.wav $W/{uneven,level1,level2}.wav demo/talke77-voice.wav $W/level3.wav <<'P'
import sys, wave, array
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]:
        r = wave.open(f); x = array.array("h", r.readframes(int(6.6 * 48000)))
        if r.getnchannels() == 1: x = array.array("h", (v for v in x for _ in "LR"))   # the voice is mono
        w.writeframes(x.tobytes().ljust(int(6.6 * 48000) * 4, b"\0"))
P
keep $W/levels.wav compte62-levels
