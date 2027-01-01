# Eq-Pu61: a drum pattern of Drum-R83's with a bass of Digi-Y83's, as it is; with the bass boosted and cut at once; with a broad boost at 10 kHz and the cut at 20; and with both and DRIVE full up.
# Then a voice as it is, and with less bass and a boost at 5 kHz. LEVEL makes them about as loud. The website cuts it into equal parts
beat() { local n; for n in 24:78:2a:50 2a:30:2a:30 26:70:2a:50 2a:30:24:60 24:70:2a:50 2a:30:26:18 26:78:2a:50 2e:60:24:40; do n=(${(s.:.)n})
  print -r -- midi 99 $n[1] $n[2] midi 99 $n[3] $n[4] run .24; done; }
line() { local n; for n in 21:70:.46 21:40:.24 28:60:.24 2b:70:.46 2d:60:.24 28:50:.24; do print -r -- midi 90 ${${(s.:.)n}[1]} ${${(s.:.)n}[2]} run ${${(s.:.)n}[3]} midi 80 ${${(s.:.)n}[1]} 0 run .01; done; }
equal() { local from=$1 to=$2; shift 2; host Eq-Pu61 aufx:Ep61 "$@" feed $from run 5.8 wav $W/$to.wav; }
host Drum-R83 Dr83 run .1 ${=$(beat)} ${=$(beat)} ${=$(beat)} run 1 wav $W/beat.wav
host Digi-Y83 Dg83 ctl '{"cmd":"patch","name":"Finger Bass"}' run .1 ${=$(line)} ${=$(line)} ${=$(line)} run 1 wav $W/line.wav
python3 - $W/song.wav $W/beat.wav $W/line.wav <<'P'
import sys, wave, array
a, b = (array.array("h", wave.open(f).readframes(int(5.8 * 48000))) for f in sys.argv[2:])
mix = array.array("h", (max(-32768, min(32767, int(1.1 * x + .9 * y))) for x, y in zip(a, b)))
with wave.open(sys.argv[1], "wb") as w: w.setparams((2, 2, 48000, 0, "NONE", "")); w.writeframes(mix.tobytes())
P
equal $W/song.wav equal1 set 'Low Boost=.6' set 'Low Atten=.5' set Level=.367
equal $W/song.wav equal2 set 'High Frequency=4' set Bandwidth=1 set 'High Boost=.6' set 'Atten Select=2' set 'High Atten=.3' set Level=.49
equal $W/song.wav equal3 set 'Low Boost=.6' set 'Low Atten=.5' set 'High Frequency=4' set Bandwidth=1 set 'High Boost=.6' set 'Atten Select=2' set 'High Atten=.3' set Drive=1 set Level=.417
equal demo/talke77-voice.wav equal4 set 'Low Frequency=3' set 'Low Atten=.5' set 'High Frequency=2' set Bandwidth=.7 set 'High Boost=.5' set Level=.583
python3 - $W/equals.wav $W/{song,equal1,equal2,equal3}.wav demo/talke77-voice.wav $W/equal4.wav <<'P'
import sys, wave, array
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]:
        r = wave.open(f); x = array.array("h", r.readframes(int(5.8 * 48000)))
        if r.getnchannels() == 1: x = array.array("h", (v for v in x for _ in "LR"))   # the voice is mono
        w.writeframes(x.tobytes().ljust(int(5.8 * 48000) * 4, b"\0"))
P
keep $W/equals.wav eqpu61-settings
