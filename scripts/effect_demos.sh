#!/bin/zsh
# Render the effects' demos into demo/, offline, after scripts/check.sh has built the bundles. The notes and patches are our own.
set -euo pipefail
cd "${0:A:h}/.."
W=target/check/demos; mkdir -p $W
host() { local n=$1 s=$2; shift 2; target/auhost "target/bundle/$n.component/Contents/MacOS/$n" $s "$@" | { grep '^run' || true; }; }

# Phase-74: one noise explosion from Duo-78, dry; through the unit; and through one with a fault
boom='{"cmd":"patch","name":"Explosion","values":{"level1":0,"level2":0,"noise":1,"noise_type":0,"cutoff":0.93,"resonance":0.12,"vcf_env":0,
  "vcf_key":0,"attack":0.005,"decay":4.5,"sustain":0,"release":4.5,"vca_env_from":1,"volume":0.8}}'
host Duo-78 Du78 ctl "${boom//$'\n'/}" run .1 midi 90 24 7F run 5 midi 80 24 0 run .5 wav $W/explosion.wav
host Phase-74 aufx:Ph74 set Output=0 feed $W/explosion.wav run 5.4 \
  set Output=1 set 'Delay Bias=0.12' set 'Control Sensitivity=0.75' feed $W/explosion.wav run 5.4 \
  set Fault=0.7 feed $W/explosion.wav run 5.4 wav demo/phase74-explosion.wav

# Tape-70: a bass phrase from Mono-82, two bars at 120 bpm, and the "gulp" before its notes. It is recorded and turned round, played into
# our reverb, and that is recorded and turned round again; then it is set 40 ms early against the dry phrase.
P=(ctl '{"cmd":"patch","name":"Tape Bass","values":{"saw":0.9,"pulse":0.5,"sub":0.6,"range":2,"cutoff":0.42,"resonance":0.25,"env_amt":0.35,"attack":0.002,"decay":0.35,"sustain":0.25,"release":0.08,"volume":0.8}}')
note() { P+=(midi 90 $1 70 run $2 midi 80 $1 0 run $3); }
P+=(run .1) L=$W/bass.wav
for n in 21:.34:.16 21:.12:.13 24:.2:.05 28:.6:.4 21:.34:.16 21:.12:.13 1F:.2:.05 1C:.7:.3; do note ${(s.:.)n}; done
host Mono-82 Mo82 $P run 1 wav $W/bass0.wav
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
cargo run -q --release -j 6 -p synth-dsp --example room -- $W/back2.wav $W/room.wav 1.6 4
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
o = wave.open('demo/tape70-gulp.wav', 'wb'); o.setnchannels(2); o.setsampwidth(2); o.setframerate(48000); o.writeframes(out.tobytes())
print(f'demo/tape70-gulp.wav: {n / 96000:.1f} s each, peak before scaling {top:.0f}')
PY
# the same phrase by hand: recorded, played from a standing start, turned round and stopped, with echo
host Tape-70 aufx:Ta70 set Input=1 set Motor=0.55 set Wow=0.3 set Drive=0.5 set Key=2 feed $W/bass.wav run 4 \
  set Input=0 set Key=1 set 'Echo Mix=0.3' set 'Echo Time=0.55' run 3.6 set Reverse=1 run 3 set Key=0 run 4 wav demo/tape70-motor.wav

# Talk-77: every house patch with its demo phrase, then the theme's, all with the same words; then Quad-78's chords speaking through the insert
python3 scripts/demo.py $W/talk77 patches/talk77/*/*.json > /dev/null
host Quad-78 Qu78 ctl '{"cmd":"patch","name":"Vortex Chords"}' run .1 midi 90 34 60 midi 90 37 60 midi 90 3b 60 midi 90 40 60 run 3.4 \
  midi 80 34 0 midi 80 37 0 midi 80 3b 0 midi 80 40 0 midi 90 32 60 midi 90 36 60 midi 90 39 60 midi 90 3e 60 run 3.4 wav $W/quad.wav
host Talk-77 aufx+:Ti77@1 ctl '{"cmd":"patch","name":"Borrowed Voice"}' set 'Noise Gate=0' set 'FX Reverb=1' feed demo/talk77-voice.wav side $W/quad.wav run 7 wav demo/talk77-insert.wav
python3 - $W <<'PY'
import pathlib, sys, wave
w = pathlib.Path(sys.argv[1], 'talk77')
o = wave.open('demo/talk77-presets.wav', 'wb'); o.setnchannels(2); o.setsampwidth(2); o.setframerate(48000)
for f in sorted(w.glob('*.wav'), key=lambda f: (f.stem == 'doctor-who-answer', f.stem)): o.writeframes(wave.open(str(f)).readframes(10**8))
PY
cp $W/talk77/doctor-who-answer.wav demo/talk77-answer.wav
