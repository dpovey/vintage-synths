# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
join() { python3 - $@ <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
}
# The clean guitar of the pedals' demos, without an amplifier, as it is: then from the cabinet at SLOW, at FAST, and at SLOW with the drive up
rotor() { local to=$1; shift; host Rotor-Le63 aufx:Ro63 "$@" wav $W/$to.wav; }
host Chorus-R82 aufx:Ch82 set Chorus=0 feed demo/guitar-chords.wav run 8 wav $W/rotor0.wav
rotor rotor1 set Drive=.3 feed demo/guitar-chords.wav run 8
rotor rotor2 set Drive=.3 set Speed=2 feed demo/guitar-chords.wav run 8
rotor rotor3 set Drive=.9 feed demo/guitar-chords.wav run 8
join $W/rotor.wav $W/rotor{0,1,2,3}.wav
keep $W/rotor.wav rotorle63-guitar
# One chord held for 12 s: from two saws as it is, then from the cabinet, which goes from SLOW to FAST after 2 s and back after 7; the same with STOP in place of SLOW
host Poly-S78 Po78 ctl $saws run .1 midi 90 32 60 midi 90 39 60 midi 90 3e 60 midi 90 42 60 run 11.4 midi 80 32 0 midi 80 39 0 midi 80 3e 0 midi 80 42 0 run .6 wav $W/held.wav
host Chorus-R82 aufx:Ch82 set Chorus=0 feed $W/held.wav run 12 wav $W/turn0.wav
rotor turn1 set Drive=.5 feed $W/held.wav run 2 set Speed=2 run 5 set Speed=0 run 5
rotor turn2 set Drive=.5 set Speed=1 feed $W/held.wav run 2 set Speed=2 run 5 set Speed=1 run 5
join $W/turn.wav $W/turn{0,1,2}.wav
keep $W/turn.wav rotorle63-speeds
