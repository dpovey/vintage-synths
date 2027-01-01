# Comp-Ad72: a drum pattern of Drum-R83's as it is, compressed, limited and gated; then a voice as it is and compressed. OUTPUT makes them about as loud. The website cuts it into equal parts
beat() { local n; for n in 24:78:2a:50 2a:30:2a:30 26:70:2a:50 2a:30:24:60 24:70:2a:50 2a:30:26:18 26:78:2a:50 2e:60:24:40; do n=(${(s.:.)n})
  print -r -- midi 99 $n[1] $n[2] midi 99 $n[3] $n[4] run .24; done; }
shape() { local from=$1 to=$2; shift 2; host Comp-Ad72 aufx:Ca72 "$@" feed $from run 5.8 wav $W/$to.wav; }
host Drum-R83 Dr83 run .1 ${=$(beat)} ${=$(beat)} ${=$(beat)} run 1 wav $W/drums.wav
shape $W/drums.wav shape1 set Ratio=3 set Threshold=3 set Attack=1 set Release=1 set Output=0.95
shape $W/drums.wav shape2 set Ratio=0 set 'Peak Limit=1' set Input=0.6 set Output=0.8
shape $W/drums.wav shape3 set Ratio=0 set Expander=2 set 'Expander Attack=2' set 'Expander Release=0.1' set 'Expander Threshold=0.3'
shape demo/talke77-voice.wav shape4 set Ratio=2 set Threshold=2 set Release=3 set Output=0.983
python3 - $W/shapes.wav $W/{drums,shape1,shape2,shape3}.wav demo/talke77-voice.wav $W/shape4.wav <<'P'
import sys, wave, array
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]:
        r = wave.open(f); x = array.array("h", r.readframes(int(5.8 * 48000)))
        if r.getnchannels() == 1: x = array.array("h", (v for v in x for _ in "LR"))   # the voice is mono
        w.writeframes(x.tobytes().ljust(int(5.8 * 48000) * 4, b"\0"))
P
keep $W/shapes.wav compad72-settings
