# Comp-Fa59: a drum pattern of Drum-R83's with a bass of Digi-Y83's, as it is; limited by a few dB in the louder moments; and limited hard with TIME CONSTANT at 1. Then a voice as it is, and limited
# at 2. OUTPUT makes them about as loud. The website cuts it into equal parts
beat() { local n; for n in 24:78:2a:50 2a:30:2a:30 26:70:2a:50 2a:30:24:60 24:70:2a:50 2a:30:26:18 26:78:2a:50 2e:60:24:40; do n=(${(s.:.)n})
  print -r -- midi 99 $n[1] $n[2] midi 99 $n[3] $n[4] run .24; done; }
line() { local n; for n in 21:70:.46 21:40:.24 28:60:.24 2b:70:.46 2d:60:.24 28:50:.24; do print -r -- midi 90 ${${(s.:.)n}[1]} ${${(s.:.)n}[2]} run ${${(s.:.)n}[3]} midi 80 ${${(s.:.)n}[1]} 0 run .01; done; }
valves() { local from=$1 to=$2; shift 2; host Comp-Fa59 aufx:Cf59 "$@" feed $from run 5.8 wav $W/$to.wav; }
host Drum-R83 Dr83 run .1 ${=$(beat)} ${=$(beat)} ${=$(beat)} run 1 wav $W/beat.wav
host Digi-Y83 Dg83 ctl '{"cmd":"patch","name":"Finger Bass"}' run .1 ${=$(line)} ${=$(line)} ${=$(line)} run 1 wav $W/line.wav
python3 - $W/song.wav $W/beat.wav $W/line.wav <<'P'
import sys, wave, array
a, b = (array.array("h", wave.open(f).readframes(int(5.8 * 48000))) for f in sys.argv[2:])
mix = array.array("h", (max(-32768, min(32767, int(1.1 * x + .9 * y))) for x, y in zip(a, b)))
with wave.open(sys.argv[1], "wb") as w: w.setparams((2, 2, 48000, 0, "NONE", "")); w.writeframes(mix.tobytes())
P
valves $W/song.wav valves1 set 'Input Gain=.6' set Threshold=.9 set 'Time Constant=1' set Output=.54
valves $W/song.wav valves2 set 'Input Gain=.9' set Threshold=1 set Output=.5
valves demo/talke77-voice.wav valves3 set 'Input Gain=.8' set Threshold=1 set 'Time Constant=1' set Output=.487
python3 - $W/valves.wav $W/{song,valves1,valves2}.wav demo/talke77-voice.wav $W/valves3.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]:
        r = wave.open(f); w.writeframes(r.readframes(int(5.8 * 48000)).ljust(int(5.8 * 48000) * 4, b"\0"))
P
keep $W/valves.wav compfa59-settings
