# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# DECAY's travel for some seconds
secs() { print $(( ($1 - 0.8) / 3.7 )); }
plate() { host Plate-Et57 aufx:Pe57 set Decay=$(secs $2) set Plate=$3 set Mix=$4 feed $1 run 6.6 wav $W/$5.wav; }
join() { python3 - $@ <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
}
# the plucked string as it is, and at 2 s with either plate; the three chords as they are, at 1 s and at 4.5 s; and only what the plate gives
plate target/sounds/guitar.wav 2 0 .35 plate1
plate target/sounds/guitar.wav 2 1 .35 plate2
plate $W/saws.wav 1 0 .35 plate3
plate $W/saws.wav 4.5 0 .35 plate4
plate $W/saws.wav 2.5 0 1 plate5
join $W/plate.wav $W/{string,plate1,plate2,chords,plate3,plate4,plate5}.wav
keep $W/plate.wav plateet57-settings
# A bass phrase of our own from Mono-R82, as it is, into the plate at 2.5 s, and with the bass cut at 3. Then a high note turned round, as it is and into the plate
P=(ctl '{"cmd":"patch","name":"Plate Bass","values":{"saw":0.9,"pulse":0.5,"sub":0.6,"range":2,"cutoff":0.42,"resonance":0.25,"env_amt":0.35,"attack":0.002,"decay":0.35,"sustain":0.25,"release":0.08,"volume":0.8}}' run .1)
for n in 1c:.3:.2 1c:.1:.15 23:.2:.05 1f:.6:.4 1c:.3:.2 28:.5:.5; do P+=(midi 90 ${${(s.:.)n}[1]} 70 run ${${(s.:.)n}[2]} midi 80 ${${(s.:.)n}[1]} 0 run ${${(s.:.)n}[3]}); done
host Mono-R82 Mo82 $P run 2.5 wav $W/low0.wav
host Mono-R82 Mo82 ${P[1,2]/\"range\":2/\"range\":3} run .1 midi 90 4c 70 run 1.2 midi 80 4c 0 run 1 wav $W/high0.wav
python3 - $W <<'P'
import array, sys, wave
w = sys.argv[1]
def read(f): return array.array("h", wave.open(f"{w}/{f}.wav").readframes(10**9))
def write(f, x, s):
    n = int(s * 48000) * 2
    top = max(map(abs, x)); x = array.array("h", (round(v * 19000 / top) for v in x[:n])); x.extend([0] * (n - len(x)))
    with wave.open(f"{w}/{f}.wav", "wb") as o: o.setparams((2, 2, 48000, 0, "NONE", "")); o.writeframes(x.tobytes())
start = 2 * 4864   # the blocks in which the patch was loaded
write("low", read("low0")[start:], 6)
x = read("high0")[start:][:2 * 48000 * 2]
back = array.array("h"); [back.extend(x[i:i + 2]) for i in range(len(x) - 2, -1, -2)]
write("back", back, 6)
P
into() { host Plate-Et57 aufx:Pe57 set Decay=$(secs 2.5) ${@:3} feed $1 run 6 wav $W/$2.wav; }
into $W/low.wav low1 set Mix=.35
into $W/low.wav low2 set Mix=.35 set 'Bass Cut=3'
into $W/back.wav back1 set Mix=.5
join $W/song.wav $W/{low,low1,low2,back,back1}.wav
keep $W/song.wav plateet57-low-and-backwards
