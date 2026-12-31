# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Tape-70: a bass phrase from Mono-R82, two bars at 120 bpm, and the "gulp" before its notes. It is recorded and turned round, played into
# our reverb, and that is recorded and turned round again; then it is set 40 ms early against the dry phrase.
P=(ctl '{"cmd":"patch","name":"Tape Bass","values":{"saw":0.9,"pulse":0.5,"sub":0.6,"range":2,"cutoff":0.42,"resonance":0.25,"env_amt":0.35,"attack":0.002,"decay":0.35,"sustain":0.25,"release":0.08,"volume":0.8}}')
note() { P+=(midi 90 $1 70 run $2 midi 80 $1 0 run $3); }
P+=(run .1) L=$W/bass.wav
for n in 21:.34:.16 21:.12:.13 24:.2:.05 28:.6:.4 21:.34:.16 21:.12:.13 1F:.2:.05 1C:.7:.3; do note ${(s.:.)n}; done
host Mono-R82 Mo82 $P run 1 wav $W/bass0.wav
tail -c +$((44 + 4 * 4864 + 1)) $W/bass0.wav > $W/bass.raw   # without the block in which the patch was loaded
python3 - $W <<'PY'
import sys, wave
w = sys.argv[1]
o = wave.open(f'{w}/bass.wav', 'wb'); o.setnchannels(2); o.setsampwidth(2); o.setframerate(48000); o.writeframes(open(f'{w}/bass.raw', 'rb').read())
PY
turn=(set Input=0 set Reverse=1 set Motor=0 set Wow=0 set Drive=0 set Key=3 tempo 120)
# the host counts from 0: bars 1 to 3, played from 4; then bars 1 to 5, played from 6
host Tape-70 aufx:Ta70 $turn set Bars=2 set 'Play From Bar=3' feed $W/bass.wav play 0 run 12 wav $W/back.wav
tail -c +$((44 + 4 * 48000 * 6 + 1)) $W/back.wav > $W/back.raw
python3 - $W <<'PY'
import sys, wave
w = sys.argv[1]
o = wave.open(f'{w}/back2.wav', 'wb'); o.setnchannels(2); o.setsampwidth(2); o.setframerate(48000); o.writeframes(open(f'{w}/back.raw', 'rb').read())
PY
cargo run -q --release -j ${SYNTH_CORES:-6} -p synth-dsp --example room -- $W/back2.wav $W/room.wav 1.6 4
host Tape-70 aufx:Ta70 $turn set Bars=4 set 'Play From Bar=5' feed $W/room.wav play 0 run 20 wav $W/gulp.wav
python3 - $W <<'PY'
import array, sys, wave
w = sys.argv[1]
read = lambda f: array.array('h', wave.open(f'{w}/{f}.wav').readframes(10**8))
dry, gulp = read('bass'), read('gulp')
at = lambda s: int(s * 48000) * 2
second = at(1)
# the first sound of the phrase is two bars after bar 6: three bars were turned round in five
gulp = gulp[at(10 + 4) - at(1.0) + at(0.04):at(20)]
dry = array.array('h', [0] * second) + dry[:at(5)]
n = max(len(dry), len(gulp)); dry.extend([0] * (n - len(dry))); gulp.extend([0] * (n - len(gulp)))
both = [d + 1.1 * g for d, g in zip(dry, gulp)]
out = [float(x) for x in dry[second:]] + [1.1 * g for g in gulp] + both
top = max(map(abs, out)); out = array.array('h', (int(x * 26000 / top) for x in out))
o = wave.open(f'{w}/both.wav', 'wb'); o.setnchannels(2); o.setsampwidth(2); o.setframerate(48000); o.writeframes(out.tobytes())
print(f'tape70-gulp: {n / 96000:.1f} s each, peak before scaling {top:.0f}')
PY
keep $W/both.wav tape70-gulp
# the same phrase by hand: recorded, played from a standing start, turned round and stopped, with echo
host Tape-70 aufx:Ta70 set Input=1 set Motor=0.55 set Wow=0.3 set Drive=0.5 set Key=2 feed $W/bass.wav run 4 \
  set Input=0 set Key=1 set 'Echo Mix=0.3' set 'Echo Time=0.55' run 3.6 set Reverse=1 run 3 set Key=0 run 4 wav $W/motor.wav
keep $W/motor.wav tape70-motor
