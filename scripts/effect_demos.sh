#!/bin/zsh
# Render the effects', the vocoders' and Mono-K78 Insert's demos into demo/, offline, after scripts/check.sh has built the bundles. The notes and patches are our own.
set -euo pipefail
cd "${0:A:h}/.."
W=target/check/demos; mkdir -p $W
host() { local n=$1 s=$2; shift 2; target/auhost "target/bundle/$n.component/Contents/MacOS/$n" $s "$@" | { grep '^run' || true; }; }
keep() { afconvert -f m4af -d aac -b 192000 $1 demo/$2.m4a; }   # why not WAV: scripts/demo.py

# The compressor every synth has: Digi-Y83's bass with soft and hard notes in turn, without it and then with it, about as loud
uneven() { local n; for n in 21:70:.4 21:18:.4 2d:30:.2 2b:7f:.2 28:20:.4 28:78:.4 26:28:.4 26:70:.4 24:18:.4 28:7f:.8; do
  print -r -- midi 90 ${${(s.:.)n}[1]} ${${(s.:.)n}[2]} run ${${(s.:.)n}[3]} midi 80 ${${(s.:.)n}[1]} 0; done; }
host Digi-Y83 Dg83 ctl '{"cmd":"patch","name":"Finger Bass"}' run .1 ${=$(uneven)} ${=$(uneven)} run 1 \
  set 'FX Compressor=1' set 'FX Compressor Threshold=0.15' set 'FX Compressor Ratio=0.8' set 'FX Compressor Level=0.81' ${=$(uneven)} ${=$(uneven)} run 1 wav $W/comp.wav
keep $W/comp.wav effects-compressor

# Echo in the song's tempo: an arpeggio at 104 bpm with a free time of 350 ms, then with a dotted eighth, which stays in time when the song goes
# to 84 halfway
chord() { local n; for n in 34 3b 40 43; do print -r -- midi $1 $n $2; done; }
host Quad-R78 Qu78 ctl '{"cmd":"patch","name":"Dotted Lanterns"}' set 'FX Echo Note=0' set 'FX Echo Time=0.523' tempo 104 play 0 run .1 \
  ${=$(chord 90 60)} run 6.9 ${=$(chord 80 0)} run 1.5 \
  set 'FX Echo Note=8' ${=$(chord 90 60)} run 6.9 tempo 84 run 7 ${=$(chord 80 0)} run 2 wav $W/echo.wav
keep $W/echo.wav effects-tempo-echo

# Chorus-R82 and Ensemble-A74: the same three chords with the effect off, then with each of its settings. The chorus hears two saws of Poly-S78, all voices
# alike and in the middle; the ensemble String-A74 without its own ensemble, and then those saws
chords() { local c n; for c in 32:39:3d:41 2e:3a:3d:41 33:3a:3f:43; do
  for n in ${(s.:.)c}; do print -r -- midi 90 $n 60; done; print -r -- run 1.4
  for n in ${(s.:.)c}; do print -r -- midi 80 $n 0; done; print -r -- run .05; done; }
saws='{"cmd":"patch","name":"Saws","values":{"b_fine":0,"b_freq":-12,"cutoff":0.62,"resonance":0.1,"env_amt":0.15,"attack":0.02,"release":0.25,"sustain":1,"vintage":0,"spread":0,"volume":0.7}}'
host Poly-S78 Po78 ctl $saws run .1 ${=$(chords)} run .7 wav $W/saws.wav
host String-A74 St74 ctl '{"cmd":"patch","name":"Bare Dividers"}' set Volume=0.5 run .1 ${=$(chords)} run .7 wav $W/strings.wav
C=(); for n in 0 1 2 3; do C+=(set Chorus=$n feed $W/saws.wav run 5.1); done
host Chorus-R82 aufx:Ch82 $C wav $W/chorus.wav
keep $W/chorus.wav chorusr82-settings
C=(); for s in strings saws; do for n in 0 1; do C+=(set Modulation=$n feed $W/$s.wav run 5.1); done; done
host Ensemble-A74 aufx:En74 $C wav $W/ensemble.wav
keep $W/ensemble.wav ensemblea74-off-on

# Phase-Cm74: one noise explosion from Duo-A78, dry; through the unit, set as in the BBC's film (a delay of 1.5 ms, sensitivity at MAX); and with the fault
boom='{"cmd":"patch","name":"Explosion","values":{"level1":0,"level2":0,"noise":1,"noise_type":0,"cutoff":0.93,"resonance":0.12,"vcf_env":0,
  "vcf_key":0,"attack":0.005,"decay":4.5,"sustain":0,"release":4.5,"vca_env_from":1,"volume":0.8}}'
host Duo-A78 Du78 ctl "${boom//$'\n'/}" run .1 midi 90 24 7F run 5 midi 80 24 0 run .5 wav $W/explosion.wav
host Phase-Cm74 aufx:Ph74 set Output=0 feed $W/explosion.wav run 5.4 \
  set Output=1 set 'Delay Bias=0.535' set 'Control Sensitivity=1' feed $W/explosion.wav run 5.4 \
  set Fault=1 feed $W/explosion.wav run 5.4 wav $W/phase.wav
keep $W/phase.wav phasecm74-explosion

# A real guitar for the pedals: demo/guitar-chords.wav stays clean, demo/guitar-lead.wav is overdriven, each without the pedal and then with it. The amplifier (scripts/guitar.py) comes after
# the pedal. guitar NAME CHORDS LEAD DB: the pedal's two sounds, and by how much its Level took them down, which the amplifier gives back
guitar() { local n=$1 k p=(); shift
  for k in demo/guitar-chords.wav:0 $1:$3; do p+=($W/$n-clean${#p}.wav); uv run -q scripts/guitar.py amp ${k%:*} $p[-1] --gain $(( 2 + ${k##*:} )); done
  for k in demo/guitar-lead.wav:0 $2:$3; do p+=($W/$n-driven${#p}.wav); uv run -q scripts/guitar.py amp ${k%:*} $p[-1] --drive $(( 19 + ${k##*:} )) --gain -6; done
  python3 - $W/$n.wav $p <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(8 * 48000).ljust(8 * 48000 * 4, b"\0"))
P
  keep $W/$n.wav $n; }

# Phase-Se68: the plucked string of target/sounds as it is, in CHORUS at 1.3 Hz and in VIBRATO at 4.5 Hz; then the three chords as they are, and in CHORUS at its slowest. The website cuts it into equal parts
python3 -c 'import sys; sys.path.insert(0, "scripts"); from sounds import sound; sound("guitar")'
host Chorus-R82 aufx:Ch82 set Chorus=0 feed target/sounds/guitar.wav run 6.6 wav $W/string.wav
host Phase-Se68 aufx:Ps68 set Intensity=0.85 set Speed=0.253 feed target/sounds/guitar.wav run 6.6 wav $W/throb1.wav
host Phase-Se68 aufx:Ps68 set Mode=1 set Intensity=0.7 set Speed=0.734 feed target/sounds/guitar.wav run 6.6 wav $W/throb2.wav
host Chorus-R82 aufx:Ch82 set Chorus=0 feed $W/saws.wav run 6.6 wav $W/chords.wav
host Phase-Se68 aufx:Ps68 set Intensity=1 set Speed=0 feed $W/saws.wav run 6.6 wav $W/throb3.wav
python3 - $W/throb.wav $W/{string,throb1,throb2,chords,throb3}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/throb.wav phasese68-settings
# the guitar, in CHORUS at 1.3 Hz
for n in chords lead; do host Phase-Se68 aufx:Ps68 set Intensity=0.85 set Speed=0.253 feed demo/guitar-$n.wav run 8 wav $W/throb-$n.wav; done
guitar phasese68-guitar $W/throb-{chords,lead}.wav 0

# Wah-Du82: the plucked string as it is, with the pedal rocked slowly, rocked twice a second, and left at 45 %; then the three chords as they are and rocked slowly. The website cuts it into equal parts
rock() { python3 -c 'import math, sys
turn, low, high = map(float, sys.argv[1:])
for i in range(375): print("set", f"Pedal={low + (high - low) * (0.5 - 0.5 * math.cos(2 * math.pi * i * 1024 / 48000 / turn)):.3f}", "run", ".021")' $@; }   # the host runs whole blocks of 1024
host Wah-Du82 aufx:Wd82 set Pedal=0 set Level=0.67 feed target/sounds/guitar.wav ${=$(rock 3.3 0 1)} wav $W/wah1.wav >/dev/null
host Wah-Du82 aufx:Wd82 set Pedal=0.1 set Level=0.67 feed target/sounds/guitar.wav ${=$(rock .5 .1 .8)} wav $W/wah2.wav >/dev/null
host Wah-Du82 aufx:Wd82 set Pedal=0.45 set Level=0.67 feed target/sounds/guitar.wav run 6.6 wav $W/wah3.wav
host Wah-Du82 aufx:Wd82 set Pedal=0 set Level=0.67 feed $W/saws.wav ${=$(rock 3.3 0 1)} wav $W/wah4.wav >/dev/null
python3 - $W/wah.wav $W/{string,wah1,wah2,wah3,chords,wah4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]:
        r = wave.open(f); w.writeframes(r.readframes(int(6.6 * 48000)).ljust(int(6.6 * 48000) * 4, b"\0"))
P
keep $W/wah.wav wahdu82-foot
# the guitar: the foot goes down and up once a beat under the chords, and once in two beats under the lead
host Wah-Du82 aufx:Wd82 set Pedal=0 set Level=0.6 feed demo/guitar-chords.wav ${=$(rock .667 0 .9)} wav $W/wah-chords.wav >/dev/null
host Wah-Du82 aufx:Wd82 set Pedal=0.1 set Level=0.6 feed demo/guitar-lead.wav ${=$(rock 1.091 .1 1)} wav $W/wah-lead.wav >/dev/null
guitar wahdu82-guitar $W/wah-{chords,lead}.wav 6

# Drive-Pc79: the plucked string as it is, with DISTORTION at 10, 40 and 100 %, and at 100 % with the FILTER up; then the three chords as they are, and with a little. The website cuts it into equal parts
drive() { host Drive-Pc79 aufx:Dp79 set Distortion=$2 set Filter=$3 set Volume=$4 feed $1 run ${6:-6.6} wav $W/$5.wav; }
drive target/sounds/guitar.wav 0.1 0.3 0.76 drive1
drive target/sounds/guitar.wav 0.4 0.4 0.62 drive2
drive target/sounds/guitar.wav 1 0.4 0.57 drive3
drive target/sounds/guitar.wav 1 1 0.68 drive4
drive $W/saws.wav 0.1 0.4 0.68 drive5
python3 - $W/drive.wav $W/{string,drive1,drive2,drive3,drive4,chords,drive5}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/drive.wav drivepc79-settings
# the guitar, before an amplifier that stays clean: the chords as they are and with a little, the lead as it is and with a lot
drive demo/guitar-chords.wav 0.15 0.35 0.62 drive-chords 8
drive demo/guitar-lead.wav 0.75 0.4 0.45 drive-lead 8
for k in demo/guitar-chords $W/drive-chords demo/guitar-lead $W/drive-lead; do uv run -q scripts/guitar.py amp $k.wav $W/${k:t}-amp.wav --gain 5; done
python3 - $W/drive-guitar.wav $W/{guitar-chords,drive-chords,guitar-lead,drive-lead}-amp.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(8 * 48000).ljust(8 * 48000 * 4, b"\0"))
P
keep $W/drive-guitar.wav drivepc79-guitar

# Flange-Eh78: the plucked string as it is, with a slow sweep, a quick and narrow one, and none; then the three chords as they are, and with a slow sweep and much COLOR. The website cuts it into equal parts
flange() { host Flange-Eh78 aufx:Fl78 set Rate=$2 set Range=$3 set Color=$4 set Mode=$5 feed $1 run ${7:-6.6} wav $W/$6.wav; }
flange target/sounds/guitar.wav 0.4 0.8 0.6 0 flange1
flange target/sounds/guitar.wav 0.9 0.3 0.4 0 flange2
flange target/sounds/guitar.wav 0.4 0.15 0.8 1 flange3
flange $W/saws.wav 0.3 0.9 0.9 0 flange4
python3 - $W/flange.wav $W/{string,flange1,flange2,flange3,chords,flange4}.wav <<'P'
import sys, wave
with wave.open(sys.argv[1], "wb") as w:
    w.setparams((2, 2, 48000, 0, "NONE", ""))
    for f in sys.argv[2:]: w.writeframes(wave.open(f).readframes(10**9))
P
keep $W/flange.wav flangeeh78-settings
# the guitar: a slow and wide sweep under the chords, more COLOR for the lead
flange demo/guitar-chords.wav 0.4 0.8 0.6 0 flange-chords 8
flange demo/guitar-lead.wav 0.4 0.8 0.8 0 flange-lead 8
guitar flangeeh78-guitar $W/flange-{chords,lead}.wav 0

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
o = wave.open(f'{w}/both.wav', 'wb'); o.setnchannels(2); o.setsampwidth(2); o.setframerate(48000); o.writeframes(out.tobytes())
print(f'tape70-gulp: {n / 96000:.1f} s each, peak before scaling {top:.0f}')
PY
keep $W/both.wav tape70-gulp
# the same phrase by hand: recorded, played from a standing start, turned round and stopped, with echo
host Tape-70 aufx:Ta70 set Input=1 set Motor=0.55 set Wow=0.3 set Drive=0.5 set Key=2 feed $W/bass.wav run 4 \
  set Input=0 set Key=1 set 'Echo Mix=0.3' set 'Echo Time=0.55' run 3.6 set Reverse=1 run 3 set Key=0 run 4 wav $W/motor.wav
keep $W/motor.wav tape70-motor

# Pitch-Ev75: an arpeggio of two chords from Poly-S78, dry, with the shimmer in the clean sound, and in the old one. Knobs from the middle turn as the cube root
arp() { local c n; for c in 39:3c:40:45:48:4c:51:4c:48:45:40:3c 35:39:3c:41:45:48:4d:48:45:41:3c:39; do for n in ${(s.:.)c} ${(s.:.)c}; do print -r -- midi 90 $n 60 run .06 midi 80 $n 0 run .04; done; done; }
pluck='{"cmd":"patch","name":"Small Saws","values":{"b_fine":0.02,"b_freq":0,"cutoff":0.5,"resonance":0.2,"env_amt":0.45,"attack":0,"decay":0.35,"sustain":0,"release":0.3,"vintage":0,"spread":0,"volume":1}}'
host Poly-S78 Po78 ctl $pluck run .1 ${=$(arp)} run .5 wav $W/arp.wav
loop=(set 'Left Manual Pitch=0.4321' set 'Right Manual Pitch=0.6134' set 'Left Added Delay=12' set 'Right Added Delay=8' set 'Right Fine Delay=0.6667' set Dry=0.6 set Wet=1)
host Pitch-Ev75 aufx:Pi75 set Line=0 feed $W/arp.wav run 6 set Line=1 set Sound=1 $loop set 'Left Feedback=0.7636' set 'Right Feedback=0.8' feed $W/arp.wav run 8 \
  set Line=0 run .1 set Line=1 set Sound=0 set 'Left Feedback=0.7' set 'Right Feedback=0.7636' feed $W/arp.wav run 8 wav $W/shimmer.wav
keep $W/shimmer.wav pitchev75-shimmer
# the plucked string of target/sounds: dry, as the plug-in opens, a fifth up in both sounds, and fifths on fifths
python3 -c 'import sys; sys.path.insert(0, "scripts"); from sounds import sound; sound("guitar")'
fifth=(set Link=1 set 'Left Pitch Select=7' set Dry=0.8 set Wet=0.6)
host Pitch-Ev75 aufx:Pi75 set Line=0 feed target/sounds/guitar.wav run 6.6 set Line=1 feed target/sounds/guitar.wav run 6.6 $fifth feed target/sounds/guitar.wav run 6.6 \
  set Sound=1 feed target/sounds/guitar.wav run 6.6 set Link=0 set 'Right Pitch Select=7' set 'Left Added Delay=12' set 'Right Added Delay=14' set 'Left Feedback=0.6' \
  set 'Right Feedback=0.6' feed target/sounds/guitar.wav run 8 wav $W/pitches.wav
keep $W/pitches.wav pitchev75-settings

# Talk-E77: the answer in the theme, and Quad-R78's chords speaking through the insert. Its patches are a reel of scripts/demo.py
python3 scripts/demo.py $W patches/talke77/songs/doctor-who-answer.json > /dev/null
keep $W/talke77-doctor-who-answer.wav talke77-answer
host Quad-R78 Qu78 ctl '{"cmd":"patch","name":"Vortex Chords"}' run .1 midi 90 34 60 midi 90 37 60 midi 90 3b 60 midi 90 40 60 run 3.4 \
  midi 80 34 0 midi 80 37 0 midi 80 3b 0 midi 80 40 0 midi 90 32 60 midi 90 36 60 midi 90 39 60 midi 90 3e 60 run 3.4 wav $W/quad.wav
host Talk-E77 aufx+:Ti77@1 ctl '{"cmd":"patch","name":"Borrowed Voice"}' set 'Noise Gate=0' set 'FX Reverb=1' feed demo/talke77-voice.wav side $W/quad.wav run 7 wav $W/insert.wav
keep $W/insert.wav talke77-insert

# Talk-E76: two chords of Quad-R78 through its insert; then one chord without the frequency shifter, and moved by 87 Hz before the bands, then after them
host Quad-R78 Qu78 ctl '{"cmd":"patch","name":"Strings"}' run .1 midi 90 30 60 midi 90 37 60 midi 90 40 60 midi 90 43 60 run 3.4 \
  midi 80 30 0 midi 80 37 0 midi 80 40 0 midi 80 43 0 midi 90 35 60 midi 90 3c 60 midi 90 41 60 midi 90 45 60 run 3.4 wav $W/strings76.wav
host Talk-E76 aufx+:Ti76@1 ctl '{"cmd":"patch","name":"Through the Wall"}' set 'Noise Gate=2' set 'FX Reverb=1' set Volume=0.58 feed demo/talke77-voice.wav side $W/strings76.wav run 7 wav $W/insert76.wav
keep $W/insert76.wav talke76-insert
host Talk-E76 aumf:Tk76 set Volume=0.52 feed demo/talke77-voice.wav midi 90 30 60 midi 90 37 60 midi 90 3c 60 midi 90 40 60 run 4 set Shift=0.543 set 'Shifter Position=1' set Shifter=1 run 4 set 'Shifter Position=2' run 4 wav $W/shifter76.wav
keep $W/shifter76.wav talke76-shifter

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
