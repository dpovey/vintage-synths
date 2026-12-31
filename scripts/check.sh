#!/bin/zsh
# Everything that can be checked without Logic, a keyboard or ears. Its test windows open behind the desktop picture; no sound.
#   scripts/check.sh                     all of it, as before a merge to main
#   scripts/check.sh phasese68 wahdu82   only these: a plug-in with its tests and its jobs; another crate's tests; or a job, by its name below
#   scripts/check.sh --changed           only what this branch can have changed since it left origin/main, or since a commit with --changed=REF (scripts/choose.py says how it knows)
# The documents and the website's sources are checked each time. A part ends with a list of what it left out.
set -euo pipefail
cd "${0:A:h}/.."
source scripts/kache.sh
mkdir -p target/check
# Two runs in this worktree would write the same files. (In different ones they can run at the same time.) The system lets the lock go when its owner ends.
zmodload zsh/system; : >> target/check/lock
zsystem flock -t 0 target/check/lock 2>/dev/null || { echo "waiting for another scripts/check.sh that uses ${PWD}/target/check"; zsystem flock target/check/lock; }
# What it has started ends with it. (Nothing can see to that after a kill -9.)
finish() { local c; for c in $(pgrep -P $1); do finish $c; kill $c 2>/dev/null || true; done; }
trap 'finish $$; exit 143' TERM HUP
rm -rf target/check/jobs; mkdir -p target/check/jobs
SECONDS=0
put() { repeat $2; do print -nu $1 +; done; }   # so many turns into a pipe
step() { printf '%-60s %3d s\n' "$1" $SECONDS; }
P=(plugins/*/bundle.env(:h:t))   # one without a bundle.env isn't ready to be shown: only its tests run
part=0 app=1 crates=() chosen=() left=()
(( ! $# )) || { set_by=$(scripts/choose.py "$@") || exit 1; eval $set_by; }
# First everything is compiled: the tests, the plug-ins with the app, and a check for Windows, at the same time. cargo takes a turn from this
# pipe for each job after its first, as from make, so the three never run more than six between them.
# A machine that hands out its cores to several such runs says with SYNTH_CORES how many this one has, and may give it a pipe that they share.
turns=target/check/turns shared=${${(M)MAKEFLAGS:#*jobserver*}:+1}; rm -f $turns; mkfifo $turns
if [[ -n $shared ]]; then   # the three have a turn each as it is, and this run has one
  exec 7<>${${MAKEFLAGS##*fifo:}%% *}; (( SYNTH_CORES < 3 )) || read -k 2 -u 7 kept
else
  exec 7<>$turns; put 7 $(( ${SYNTH_CORES:-6} - 3 ))
  export MAKEFLAGS="-j${SYNTH_CORES:-6} --jobserver-auth=fifo:$PWD/$turns"
fi
compile_tests() { scripts/tests.py --build $crates; }
compile_plugins() {
  (( ! $#P )) || cargo build --release -p${^P} --features ${(j:,:)${P/%//plugin}} || return 1
  for p in $P; do scripts/bundle.sh $p --built || return 1; done
  (( ! app )) || scripts/app.sh
}
compile_windows() {
  local some=($P $crates) which=(--workspace) features=(); (( ! part )) || which=(-p${^${(u)some}})
  (( ! $#P )) || features=(--features ${(j:,:)${P/%//plugin}})
  CLAP_WRAPPER_NO_CPP=1 cargo check $which $features --target x86_64-pc-windows-msvc
}
no_gpl() {
  for p in $P; do ! cargo tree -p $p --features plugin -e normal --prefix none -f '{p} {l}' | grep -vE 'LGPL.* OR |MIT' | grep GPL || { echo "FAIL GPL code in $p"; exit 1; }; done
  (( ! app )) || ! cargo tree -p synth-app -e normal --prefix none -f '{p} {l}' | grep -vE 'LGPL.* OR |MIT' | grep GPL || { echo "FAIL GPL code in the app"; exit 1; }
}
documents() { scripts/docs.py; }
first=(documents)
(( part && ! $#crates )) || first+=compile_tests
(( part && ! $#P && ! app )) || first+=(compile_plugins no_gpl)
# if Rust has that target (rustup target add x86_64-pc-windows-msvc)
(( $#first == 1 )) || [[ -d "$(rustc --print sysroot)/lib/rustlib/x86_64-pc-windows-msvc/lib" ]] && first+=compile_windows || echo "skip Windows: rustup target add x86_64-pc-windows-msvc"
# runs functions at the same time, and prints what the failed ones said
together() {
  local j ids=() bad=0
  for j in $@; do ( $j ) > target/check/$j.txt 2>&1 & ids+=$!; done
  for j in $@; do wait ${ids[1]} || { grep -A6 -E '^error|FAIL|panicked' target/check/$j.txt || tail -20 target/check/$j.txt; echo "FAIL $j"; bad=1; }; shift ids; done
  return $bad
}
if (( $#P )); then
clang -O2 -fobjc-arc -framework AppKit -framework AudioToolbox -framework AudioUnit -framework CoreAudioKit scripts/auhost.m -o target/auhost
clang -O2 -Wall -fobjc-arc -framework AppKit -framework AudioToolbox -framework AudioUnit -framework CoreAudioKit scripts/panels.m -o target/panels
clang++ -std=c++17 -O1 -I vendor/clap-wrapper/external/clap/include -I vendor/clap-wrapper/external/vst3sdk scripts/formats.cpp -o target/formats
fi
together $first || exit 1
[[ -n $shared ]] && print -nu 7 ${kept:-} || unset MAKEFLAGS; exec 7>&-
step "ok   ${${(M)first:#compile_*}:+compiles${${(M)first:#*windows}:+, for Windows too}; }${${(M)first:#no_gpl}:+no GPL code; }documents"
use() { DYLIB=target/bundle/$1.component/Contents/MacOS/$1; SUB=$2; echo "-- $1"; }
# What works a core hard waits for its turn: there are sixteen over all jobs, or as many as this run has cores
turn() { local r=0 n=1 t; [[ $1 != <-> ]] || { n=$1; shift; }; read -k $n -u 6 t; "$@" || r=$?; print -nu 6 $t; return $r; }
# for what starts several of its own. Only one job may ask for half of the turns, or two would each wait for the other's
one=() half=(); [[ -z ${SYNTH_CORES:-} ]] || { one=(env SYNTH_CORES=1); n=$(( (SYNTH_CORES + 1) / 2 )); half=($n env SYNTH_CORES=$n); }
host() { turn target/auhost $DYLIB $SUB "$@" | grep -v clap-wrapper; }
# Most checks are this one: a synth of its own, and a value read from it at the end. A job goes on while they run.
expect() {
  local out=target/check/jobs/$j.$(( ++asked )).txt
  { asks "$@" || true; } > $out 2>&1 &
  answers+=($! $out)
}
asks() { local want="$1"; shift; local got; got=$(host "$@" | grep ' = ' | tail -1); [[ "$got" == ${~want} ]] && echo "ok   $want" || echo "FAIL $SUB wanted $want, got $got"; }

pitches() { host open midi 90 39 64 "$@" run .1 | sed -n 's/^run 0.50.*pitch \(.*\)\.. to \(.*\)\.. Hz/\1-\2/p' | tr '\n' ' '; }
bent() { local want="$1"; shift; local got=$(pitches "$@"); [[ $got == ${~want} ]] && echo "ok   bender: $got" || { echo "FAIL bender: wanted $want, got $got"; exit 1; }; }

# the pitch in the middle of each step; at this tempo a sixteenth is 20 blocks.
steps() { local want="$1" n=$2; shift 2; local a=() i; for ((i = 0; i < n; i++)); do a+=(run .02 run .06 run .025); done
  local got=$(host tempo 140.625 "$@" $a | sed -n 's/^run 0.06.*pitch \(.*\)\.. to \(.*\)\.. Hz/\1-\2/p' | tr '\n' ' ')
  [[ $got == ${~want} ]] && echo "ok   arpeggio: $got" || { echo "FAIL arpeggio: wanted $want, got $got"; exit 1; }; }

# groups of checks, side by side, each in its own windows
mono() {
use Mono-R82 Mo82
[[ $(host open onto docs/using.md | tail -1) == *refused* ]] && echo 'ok   a file that is dropped on it is refused' || { echo 'FAIL a synth without samples took a file'; exit 1; }
host midi 90 45 64 run 1 midi 80 45 0 run 1.5 run .5 state
# a slider dragged, a rotary switch by its label and by its knob, a slider switch by its label, the slide switch, presets
expect 'Cutoff = 0.85*'    open drag 701 142 -16 get Cutoff
expect 'Range = 3.0000'    open click 350 122 get Range
expect 'LFO Shape = 2.0000' open drag 196 144 -110 get 'LFO Shape'
expect 'Range = 1.0000'    open click 324 76 get Range   # its title is not a position
expect 'Sub Mode = 2.0000' open click 600 163 get 'Sub Mode'
expect 'VCA Mode = 1.0000' open click 892 154 get 'VCA Mode'
expect 'Trigger = 2.0000'  open drag 1026 122 40 get Trigger
expect 'Glide Mode = 1.0000' open click 125 426 get 'Glide Mode'
expect 'Bend Range = 12.0000' open drag 28 460 -30 get 'Bend Range'
expect 'Resonance = 0.8200' open click 731 255 click 731 255 get Resonance
# the arpeggio buttons: one at a time, and pushing the lit one turns it off; hold; the clock by its label and its knob
expect 'Arpeggio = 2.0000' open click 190 247 click 223 247 get Arpeggio
expect 'Arpeggio = 0.0000' open click 190 247 click 190 247 get Arpeggio
expect 'Hold = 1.0000'     open click 302 247 get Hold
expect 'Arpeggio Clock = 4.0000' open click 397 236 get 'Arpeggio Clock'
expect 'Arpeggio Clock = 6.0000' open drag 380 264 -180 get 'Arpeggio Clock'
expect 'Transpose = 2.0000' open click 163 474 get Transpose
expect 'Bend Filter = 1.0000' open drag 59 470 -30 get 'Bend Filter'
expect 'Bend Mod = 0.0000' open drag 92 455 30 get 'Bend Mod'
}
mono_midi() {
use Mono-R82 Mo82
# a Launchkey MK4 encoder (channel 16, CC 21 as MK3; value 0x10) far from the cutoff: must wait; then crosses it
expect 'Cutoff = 0.6000'   open midi BF 15 10 run .1 click 600 40 get Cutoff
expect 'Cutoff = 0.7*'     open midi BF 15 10 run .1 midi BF 15 60 run .1 click 600 40 click 600 40 get Cutoff
# a Launchkey MK2 in Basic mode (channel 1): its first knob, CC 21, and its first slider, CC 41; and its ninth, CC 7, is not bound
expect 'Cutoff = 0.7*'     open midi B0 15 10 run .1 midi B0 15 60 run .1 click 600 40 click 600 40 get Cutoff
expect 'Volume = 0.8000'   open midi B0 07 7F run .1 midi B0 07 00 run .1 click 600 40 click 600 40 get Volume
# turned with the window closed: a project keeps what is heard, and one loaded over it ends it. It keeps what the host set afterwards, too
local d=target/check/closed; rm -rf $d; mkdir -p $d
turn=(midi B0 15 10 run .1 midi B0 15 60 run .1)
host save $d/before.aupreset $turn save $d/turned.aupreset set Cutoff=.3 run .1 save $d/set.aupreset > /dev/null
expect 'Cutoff = 0.7559' load $d/turned.aupreset get Cutoff
expect 'Cutoff = 0.3000' load $d/set.aupreset get Cutoff
expect 'Cutoff = 0.6000' $turn load $d/before.aupreset run .1 open click 600 40 click 600 40 get Cutoff
local note=(midi 90 30 64 run .5) heard loaded plain
heard=$(host $turn $note | tail -1 | sed 's/ cpu.*%//') loaded=$(host load $d/turned.aupreset run .1 run .1 $note | tail -1 | sed 's/ cpu.*%//') plain=$(host run .1 run .1 $note | tail -1 | sed 's/ cpu.*%//')
[[ $heard == $loaded && $heard != $plain ]] && echo "ok   a project saved with the window closed" || { echo "FAIL a project saved with the window closed: $heard, then $loaded"; exit 1; }
# learn: right-click the resonance slider, turn CC 74 on channel 1
expect 'Resonance = 0.75*'  open rclick 731 142 midi B0 4A 0E run .1 midi B0 4A 60 run .1 click 600 40 click 600 40 get Resonance
# the bender: sideways bends A3 by the range (2 semitones), up brings in vibrato, and it springs back, modulation to
# where the keyboard's wheel had it; bending alone adds no vibrato
bent '220-220 246-246 220-220 ' run .3 run .5 hold 92 547 60 -4 run .3 run .5 drop run .3 run .5
bent '20?-23? 220-220 ' run .3 hold 92 547 0 -40 run .3 run .5 drop run .3 run .5
bent '21?-22? 20?-23? 21?-22? ' midi B0 01 20 run .3 run .5 hold 92 547 0 -40 run .3 run .5 drop run .3 run .5
# reset all controllers brings the wheels back
bent '220-220 ' midi B0 01 7F midi E0 7F 7F run .1 midi B0 79 00 run .3 run .5
# the keyboard's pitch wheel still bends while the lever is pushed
bent '23?-26? 246-246 ' run .3 hold 92 547 0 -40 midi E0 7F 7F run .3 run .5 drop run .3 run .5
# a key on the panel's keyboard
host open hold 210 560 0 0 run .3 | grep -q 'peak 0.[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
host open midi 90 30 64 midi BF 15 10 run .1 rclick 731 142 shot target/check/learn.png
host open click 731 255 click 731 255 click 731 255 click 600 40 midi 90 2D 64 shot target/check/preset.png
}
glow() {
# whether played keys glow is the computer's to keep: the next start and the next synth find it, and a saved project says nothing of it
local home="$PWD/target/check/glow-home" kept="target/check/glow-home/Library/Application Support/vintage-synths/glow-on-played-keys" d=target/check/glow i
rm -rf $home $d; mkdir -p $home $d
here() { HOME=$home VINTAGE_SYNTHS_GLOW= host "$@" >/dev/null; }
same() { cmp -s $d/$1 $d/$2; }
use Mono-R82 Mo82
here open midi 90 3C 64 shot $d/before.png save $d/before.aupreset
[[ ! -e $kept ]] || { echo "FAIL it wrote the setting by itself"; exit 1; }
here open rclick 210 560 run .1 click 301 543 run .1 save $d/after.aupreset
[[ $(<$kept) == on ]] && echo "ok   the box on the keys" || { echo "FAIL the box on the keys"; exit 1; }
for i in before after; do plutil -convert xml1 -o - $d/$i.aupreset > $d/$i.xml; done
same before.xml after.xml && echo "ok   not in a project" || { echo "FAIL a project keeps it"; exit 1; }
here open midi 90 3C 64 shot $d/on.png
! same before.png on.png && echo "ok   the next start" || { echo "FAIL the next start forgot it"; exit 1; }
use Twin-Y77 Tw77
here open midi 90 3C 64 shot $d/other.png; host open midi 90 3C 64 shot $d/other-off.png
! same other.png other-off.png && echo "ok   another synth" || { echo "FAIL another synth doesn't know"; exit 1; }
[[ $(<$kept) == on ]] || { echo "FAIL a film changed the setting"; exit 1; }
}
arpeggio() {
use Mono-R82 Mo82
# A2 C#3 E3 are 110, 138.6 and 164.8 Hz
A='1[01][09]-1[01][09] ' C='13[89]-13[89] ' E='16[45]-16[45] '
chord=(midi 90 2D 64 midi 90 31 64 midi 90 34 64)
steps $A$C$E$C$A 5   set Arpeggio=2 set 'Arpeggio Clock=4' $chord
steps $A$C$E$A 4     set Arpeggio=1 set 'Arpeggio Clock=4' play 7 $chord
# hold: the keys come up and it goes on; a slower song slows it
steps $A$E$C$A 4     set Arpeggio=3 set Hold=1 set 'Arpeggio Clock=4' play 0 $chord midi 80 2D 0 midi 80 31 0 midi 80 34 0
steps $A$A$C$C$E 5   set Arpeggio=1 set 'Arpeggio Clock=4' tempo 70.3125 play 0 $chord
steps $A$A$C$C$E 5   set Arpeggio=1 set 'Arpeggio Clock=2' $chord
}
export SYNTH_TIMEOUT=60
# waits until the synth in process $pid can be reached; then $s speaks to it
answers() {
  local end=$((SECONDS + 120)); s=(scripts/synth --to $pid)
  until $s get cutoff >/dev/null 2>&1; do kill -0 $pid && ((SECONDS < end)) || { echo "FAIL no synth in process $pid"; kill $pid; exit 1; }; sleep .1; done
}
poly() {
use Poly-S78 Po78
host midi 90 30 64 midi 90 34 64 midi 90 37 64 midi 90 3B 64 midi 90 3E 64 run 1 state
host open midi 90 30 64 midi 90 34 64 midi 90 37 64 shot target/check/polys78.png
# the control socket: a patch from the library, a set by text, a mistake that must change nothing, notes, and the list
said() { local want="$1"; shift; host "$@" | grep '^ctl' | tail -1 | grep -qF "$want" && echo "ok   $want" || { echo "FAIL wanted $want"; exit 1; }; }
said '"id":"cutoff","max":1.0,"min":0.0,"name":"Cutoff","text":"5.9","value":0.588' ctl '{"cmd":"patch","name":"rule the world chords"}' ctl '{"cmd":"get"}'
said '"text":"Full"' ctl '{"cmd":"set","values":{"track":"Full"}}' ctl '{"cmd":"get"}'
expect 'Cutoff = 0.2500' open ctl '{"cmd":"set","values":{"cutoff":0.25}}' click 480 60 get Cutoff
said '"text":"5.0","value":0.5' ctlbad '{"cmd":"set","values":{"cutoff":0.25,"nonsense":1}}' ctl '{"cmd":"get"}'
said '"name":"Voices","text":"10"' ctl '{"cmd":"set","values":{"voices":10}}' ctl '{"cmd":"get"}'
said '"preset":"Warm Pad"' ctl '{"cmd":"patch","name":"warm pad"}' ctl '{"cmd":"info"}'
levels() { host "$@" | sed -n 's/^run.*peak \([^ ]*\).*/\1/p' | tr '\n' ' '; }
# notes; then a held pedal, which only panic ends
got=$(levels ctlbad '{"cmd":"notes","on":[60]}' run .1 ctl '{"cmd":"notes","on":[60]}' run .2 midi B0 40 7F run .05 ctl '{"cmd":"notes","off":[60]}' run 3 run .1 ctl '{"cmd":"panic"}' run 6 run .1)
[[ $got == '0.0000 0.'*[1-9]*' 0.'*' 0.'*' 0.'*' 0.0000 ' && ${${=got}[4]} != 0.0000 ]] && echo "ok   notes and panic: $got" || { echo "FAIL notes and panic: $got"; exit 1; }
# the preset list: hover over one entry, click another
host open click 1079 27 rclick 390 162 shot target/check/list.png
expect 'Cutoff = 0.3300' open click 1079 27 click 390 243 click 480 60 get Cutoff
# the command-line tool against a synth running in real time, for as long as the tool needs
target/auhost $DYLIB $SUB live 900 > target/check/live.txt 2>&1 & local pid=$!
answers
$s patch "warm pad"; $s set cutoff=0.7 track=Full fx_chorus=On fx_chorus_mix=0.3 fx_echo_time='250 ms'; $s play "60+64:.3:.1 67:.2:~ 72:.2"
rm -f target/check/saved.json; $s save target/check/saved.json; for x in '"cutoff": 0.7' '"fx_chorus": 1.0' '"fx_chorus_mix": 0.3' '"fx_echo_time": 0.25'; do grep -q "$x" target/check/saved.json; done
[[ $($s get track) == *Full* && $(scripts/synth list) == *"process $pid, preset Warm Pad"* ]] || { echo "FAIL scripts/synth"; kill $pid; exit 1; }
kill $pid; wait $pid; [[ $(<target/check/live.txt) != *'peak 0.0000'* ]] && echo "ok   scripts/synth" || { echo "FAIL scripts/synth played nothing"; exit 1; }
}
three() {
use Mono-M70 Mo70
host midi 90 24 64 midi 90 30 64 run 1 midi 80 24 0 run 1 midi 80 30 0 run 3 state
# a knob drag, a selector's printed position, a pointer knob drag, two rockers, a preset
expect 'Cutoff Frequency = 0.6*' open drag 893 130 -24 get "Cutoff Frequency"
expect 'Osc 1 Range = 1.0000'    open click 263 109 get "Osc 1 Range"
expect 'Osc 3 Waveform = 1.0000' open click 427 297 get "Osc 3 Waveform"
expect 'Osc 2 Range = 5.0000'    open drag 286 226 -90 get "Osc 2 Range"
expect 'Glide On = 1.0000'       open click 71 462 get "Glide On"
expect 'Osc 3 Control = 1.0000'  open click 224 320 get "Osc 3 Control"
expect 'Emphasis = 0.0800'       open click 1194 20 click 1194 20 get Emphasis
# a Launchkey MK4 encoder far from the cutoff waits, then crosses it
expect 'Cutoff Frequency = 0.5000' open midi BF 15 10 run .1 click 440 20 get "Cutoff Frequency"
expect 'Cutoff Frequency = 0.7*'   open midi BF 15 10 run .1 midi BF 15 60 run .1 click 440 20 click 440 20 get "Cutoff Frequency"
host open midi 90 30 64 shot target/check/monom70.png
}
polyr82() {
use Poly-R82 Po82
# six voices with the chorus, which is on by default
host midi 90 30 64 midi 90 34 64 midi 90 37 64 midi 90 3B 64 midi 90 3E 64 midi 90 41 64 run 1 state
host open midi 90 30 64 midi 90 37 64 midi 90 40 64 shot target/check/polyr82.png
expect 'VCF Freq = 0.8*'  open drag 659 207 -18 get 'VCF Freq'
expect 'PWM Mode = 2.0000' open click 426 234 get 'PWM Mode'
expect 'Octave Transpose = 2.0000' open click 225 444 get 'Octave Transpose'
# the chorus buttons: I is on; II joins it; I goes; OFF
expect 'Chorus = 3.0000'  open click 1062 215 get Chorus
expect 'Chorus = 2.0000'  open click 1062 215 click 1043 215 get Chorus
expect 'Chorus = 0.0000'  open click 1062 215 click 1023 215 get Chorus
expect 'Chorus = 1.0000'  open click 1043 124 get Chorus   # its title is not a button
# the LFO pad is on only while it is pressed: a wide, fast vibrato, with the trigger switch at manual and no chorus
vib=(click 1023 215 click 326 223 drag 374 250 -60)
bent '220-220 1??-2[3-9]? 220-220 ' $vib run .3 run .5 hold 150 446 0 0 run .3 run .5 drop run .3 run .5
# the bender, with the DCO slider at 6 and no chorus: up a tone and more, and back
bent '220-220 247-247 220-220 ' click 1023 215 run .3 run .5 hold 169 508 60 0 run .3 run .5 drop run .3 run .5
host open hold 370 522 0 0 run .3 | grep -q 'peak 0.[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# the arrow beside the display: Init, then the first preset
expect 'VCF Env = 0.[1-9]*' open click 1296 192 click 1296 192 click 600 40 get 'VCF Env'
}
duoa78() {
use Duo-A78 Du78
# two notes held: the low one from oscillator 1, the high one from oscillator 2
host set 'Mixer VCO 2=0.9' midi 90 30 64 midi 90 37 64 run 1 state
host open midi 90 30 64 midi 90 37 64 shot target/check/duoa78.png
expect 'VCF Frequency = 0.[67]*' open drag 772 100 -20 get 'VCF Frequency'
# switches: by the lower label, by the upper one, and a middle position without a label
expect 'Mixer Source 1 = 1.0000' open click 770 438 get 'Mixer Source 1'
expect 'Mixer Source 1 = 0.0000' open click 770 438 click 770 378 get 'Mixer Source 1'
expect 'Sync = 1.0000' open click 514 118 get Sync
expect 'Transpose = 2.0000' open click 128 326 get Transpose
expect 'Transpose = 1.0000' open click 128 326 click 128 296 get Transpose
# the pads: flat, vibrato and sharp for as long as they are pressed, harder towards the front
bent '220-220 16[4-9]-16[4-9] 220-220 ' run .3 run .5 hold 51 439 0 0 run .3 run .5 drop run .3 run .5
bent '220-220 29[0-4]-29[0-4] 220-220 ' run .3 run .5 hold 145 439 0 0 run .3 run .5 drop run .3 run .5
bent '220-220 20?-23? 220-220 ' run .3 run .5 hold 98 439 0 0 run .3 run .5 drop run .3 run .5
host open hold 210 640 0 0 run .3 | grep -q 'peak 0.[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey knob waits until it reaches the slider
expect 'VCF Frequency = 0.5500' open midi BF 15 10 run .1 click 600 505 get 'VCF Frequency'
expect 'VCF Frequency = 0.7*' open midi BF 15 10 run .1 midi BF 15 60 run .1 click 600 505 click 600 505 get 'VCF Frequency'
# the arrow beside the display: Init, then the first preset
host open click 405 526 click 405 526 click 600 505 shot target/check/duoa78_preset.png
expect 'VCF Frequency = 0.3600' open click 405 526 click 405 526 click 600 505 get 'VCF Frequency'
}
quadr78() {
use Quad-R78 Qu78
# four voices with the ensemble
host set Ensemble=1 midi 90 30 64 midi 90 37 64 midi 90 3C 64 midi 90 40 64 run 1 state
host open midi 90 30 64 midi 90 34 64 midi 90 39 64 shot target/check/quadr78.png
expect 'LPF Cutoff = 0.[89]*' open drag 874 199 -20 get 'LPF Cutoff'
expect 'LFO Wave = 2.0000' open click 467 212 get 'LFO Wave'
expect 'VCO Wave = 0.0000' open click 703 198 get 'VCO Wave'
expect 'Noise = 1.0000' open click 785 226 get Noise
expect 'Bender VCF = 0.0000' open click 117 401 get 'Bender VCF'
# the buttons: one mode at a time; ensemble and hold by themselves
expect 'Mode = 4.0000' open click 230 583 click 326 583 get Mode
expect 'Ensemble = 1.0000' open click 166 583 get Ensemble
expect 'Hold = 1.0000' open click 446 583 click 446 583 click 446 583 get Hold
# the lever bends by the amount set above it, and springs back; switched to the LFO it brings in vibrato instead
bent '219-219 246-246 219-219 ' run .3 run .5 hold 159 488 60 0 run .3 run .5 drop run .3 run .5
bent '219-219 210-229 219-219 ' set 'Bender VCO=0' run .3 run .5 hold 159 488 60 0 run .3 run .5 drop run .3 run .5
host open hold 300 500 0 0 run .3 | grep -q 'peak 0.[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# the arpeggio in the song's sixteenths: up through the octaves; held, it goes on
arp=(set 'VCA Release=0' set 'Arpeggio Clock=0' set 'Ext Clock=3' set Mode=0)
C='13[01]-13[01] ' E='16[45]-16[45] ' G='19[56]-19[56] '
steps "$C$E${G}26[12]-26[12] 3[23][0-9]-3[23][0-9] " 5 $arp midi 90 30 64 midi 90 34 64 midi 90 37 64
steps "$C$E${G}26[12]-26[12] " 4 $arp set Hold=1 play 0 midi 90 30 64 midi 90 34 64 midi 90 37 64 midi 80 30 0 midi 80 34 0 midi 80 37 0
# the arrow beside the display: Init, then the first preset
expect 'LPF Cutoff = 0.1090' open click 941 581 click 941 581 click 700 40 get 'LPF Cutoff'
}
octaob80() {
use Octa-Ob80 Oc80
# eight voices, through each filter
all8=(); for n in 24 2b 30 34 37 3c 40 43; do all8+=(midi 90 $n 64); done
host $all8 run 1 state
host set '4 Pole=1' set Noise=1 set 'Freq Mod Osc 1=1' set 'Freq Mod Depth=0.2' $all8 run 1
# knobs, buttons alone, and rows of which one is on; the lit one of OSC 2 goes out, a waveform's stays
expect 'Filter Frequency = 0.7*' open drag 806 172 -20 get 'Filter Frequency'
expect '4 Pole = 1.0000' open click 945 226 get '4 Pole'
expect 'Osc 2 = 1.0000' open click 828 226 get 'Osc 2'
expect 'Osc 2 = 0.0000' open click 862 226 get 'Osc 2'
expect 'Osc 1 Wave = 1.0000' open click 569 226 click 569 226 get 'Osc 1 Wave'
expect 'LFO Wave = 2.0000' open click 315 328 get 'LFO Wave'
expect 'Transpose = 2.0000' open click 187 576 get Transpose
expect 'Vibrato Wave = 0.0000' open click 71 526 click 71 526 get 'Vibrato Wave'
# two patches: the panel's knobs are those of the half it shows; the lit button of SPLIT and DOUBLE goes out, that of LOWER and UPPER stays
expect 'Upper Filter Frequency = 0.7*' open click 531 315 click 663 315 drag 806 172 -20 get 'Upper Filter Frequency'
expect 'Filter Frequency = 0.6000' open click 531 315 click 663 315 drag 806 172 -20 get 'Filter Frequency'
expect 'Keyboard = 2.0000' open click 531 315 click 565 315 get Keyboard
expect 'Keyboard = 0.0000' open click 565 315 click 565 315 get Keyboard
expect 'Panel Half = 1.0000' open click 663 315 click 663 315 get 'Panel Half'
expect 'Split Point = 31.0000' open drag 531 368 -20 get 'Split Point'
expect 'Levers Lower = 0.0000' open click 104 464 get 'Levers Lower'
host ctl '{"cmd":"set","values":{"keyboard":"Split","split":"F#3","u_cutoff":"1 kHz"}}' ctl '{"cmd":"get"}' > target/check/both.txt
for want in '"id":"split","max":96.0,"min":36.0,"name":"Split Point","text":"F#3"' '"name":"Upper Filter Frequency","text":"1.00 kHz"' '"name":"Filter Frequency","text":"523 Hz"'; do grep -qF "$want" target/check/both.txt && echo "ok   $want" || { echo "FAIL wanted $want"; exit 1; }; done
for mode in 0 1 2; do host set Keyboard=$mode set "Split Point=17" $all8 run 1; host set Keyboard=$mode set "Split Point=17" set "4 Pole=1" set Noise=1 set 'Upper 4 Pole=1' set 'Upper Noise=1' $all8 run 1; done
host set Keyboard=1 set 'Panel Half=1' set 'Upper Filter Frequency=.3' run .1 state
# a project from the version with one patch, over a synth that plays two
old=(load plugins/octaob80/before-halves.aupreset)
expect 'Keyboard = 0.0000' set Keyboard=2 set 'Panel Half=1' run .1 $old run .1 get Keyboard
expect 'Panel Half = 0.0000' set Keyboard=2 set 'Panel Half=1' run .1 $old run .1 get 'Panel Half'
expect 'Filter Frequency = 0.5100' $old run .1 get 'Filter Frequency'
# the bender: a whole step with NARROW, an octave without
bent '220-220 24[67]-24[67] 220-220 ' set Variation=0 set 'Osc 2=0' run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
bent '220-220 4[34]?-4[34]? ' set Variation=0 set 'Osc 2=0' set 'Bend Narrow=0' run .3 run .5 midi E0 7F 7F run .3 run .5
# CHORD takes the keys that are down, and one key then plays them all, until it is let go
held() { host "$@" run .3 | tail -1 | sed 's/.*rms \([^ ]*\).*/\1/'; }
keys=(open midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1 click 153 226 run .1 midi 80 30 0 midi 80 37 0 midi 80 40 0 run 3)
one=$(held $keys) three=$(held $keys midi 90 32 64)
(( one < 0.0001 && three > 0.01 )) && echo "ok   chord: $three, let go $one" || { echo "FAIL chord: $three, let go $one"; exit 1; }
host open hold 300 580 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey knob waits until it reaches the cutoff; a fader moves an envelope
expect 'Filter Frequency = 0.7*' open midi BF 15 10 run .1 midi BF 15 60 run .1 click 700 40 click 700 40 get 'Filter Frequency'
expect 'Filter Attack = 0.5*' open midi BF 05 00 run .1 midi BF 05 40 run .1 click 700 40 click 700 40 get 'Filter Attack'
# a patch, as in the manual's picture
host open ctl '{"cmd":"patch","name":"cold front"}' midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1 shot target/check/octaob80.png
host open ctl '{"cmd":"patch","name":"two weathers"}' click 663 315 midi 90 30 64 run .1 shot target/check/octaob80-double.png
}
octar81() {
use Octa-R81 Oc81
# eight voices with everything that moves another thing on, through each slope
all8=(); for n in 24 2b 30 34 37 3c 40 43; do all8+=(midi 90 $n 64); done
host $all8 run 1 state
host set Sync=1 set 'Cross Mod=1' set 'VCO LFO Mod=1' set 'VCF Resonance=1' set 'VCF LFO Mod=1' set 'VCF Slope=1' $all8 run 1
# sliders, knobs, switches, and rows of coloured buttons: the lit one of ARPEGGIO MODE goes out, that of ASSIGN MODE stays
expect 'VCF Cutoff = 0.[89]*' open drag 969 206 -20 get 'VCF Cutoff'
expect 'VCO-1 Range = 2.0000' open drag 533 214 -40 get 'VCO-1 Range'
expect 'VCO-2 Range = 2[0-9].0000' open drag 718 214 -50 get 'VCO-2 Range'
expect 'Sync = 1.0000' open click 644 226 get Sync
expect 'Arpeggio = 1.0000' open click 237 368 get Arpeggio
expect 'Arpeggio = 0.0000' open click 237 368 click 237 368 get Arpeggio
expect 'Assign Mode = 0.0000' open click 427 368 click 427 368 get 'Assign Mode'
expect 'LFO Mod = 1.0000' open click 226 452 get 'LFO Mod'
# two patches: the panel's controls are those of the half that PANEL MODE shows
expect 'Upper VCF Cutoff = 0.[89]*' open click 629 368 click 761 368 drag 969 206 -20 get 'Upper VCF Cutoff'
expect 'VCF Cutoff = 0.6000' open click 629 368 click 761 368 drag 969 206 -20 get 'VCF Cutoff'
expect 'Key Mode = 1.0000' open click 659 368 get 'Key Mode'
expect 'Split Point = 31.0000' open drag 812 368 -20 get 'Split Point'
for mode in 0 1 2; do host set "Key Mode=$mode" set 'Split Point=48' $all8 run 1; host set "Key Mode=$mode" set 'Split Point=48' set 'Upper Assign Mode=1' set Arpeggio=3 set 'Arpeggio Range=3' $all8 run 1; done
# the bender: a whole step, and an octave with the slider up. Each voice is a cent or two out
pure=(set 'Source Mix=0' set 'VCO-1 Wave=0')
bent '2[12][90]-2[12][90] 24[5-8]-24[5-8] 2[12][90]-2[12][90] ' $pure run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
bent '2[12][90]-2[12][90] 4[34]?-4[34]? ' $pure set 'Bend VCO=1' run .3 run .5 midi E0 7F 7F run .3 run .5
host open hold 400 580 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a patch, as in the manual's picture, and one of two
host open ctl '{"cmd":"patch","name":"brass buttons"}' midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1 shot target/check/octar81.png
host open ctl '{"cmd":"patch","name":"pier and promenade"}' click 761 368 midi 90 24 64 midi 90 40 64 run .1 shot target/check/octar81-split.png
}
twiny77() {
use Twin-Y77 Tw77
# eight voices of two layers with everything on
all8=(); for n in 24 2b 30 34 37 3c 40 43; do all8+=(midi 90 $n 64); done
host $all8 run 1 state
host set 'Ring Modulation=0.5' set 'Tremolo/Chorus=1' set 'Sub Osc VCF=0.3' set 'II Square=1' $all8 run 1
# touch, from MIDI to sound: a harder key is louder; the same key pressed is louder and another's pressure is not; the pressure of
# the whole keyboard and the mod wheel do the same to every key, and letting go undoes it
level() { host set 'Voice Spread=0' set 'Touch VCO=0' "$@" run .4 | tail -1 | sed 's/.*rms \([^ ]*\).*/\1/'; }
soft=$(level midi 90 40 20 run .5) hard=$(level midi 90 40 7F run .5)
rest=$(level midi 90 40 40 run .5 run .2) other=$(level midi 90 40 40 run .5 midi A0 43 7F run .2)
key=$(level midi 90 40 40 run .5 midi A0 40 7F run .2) all=$(level midi 90 40 40 run .5 midi D0 7F 00 run .2) wheel=$(level midi 90 40 40 run .5 midi B0 01 7F run .2)
gone=$(level midi 90 40 40 run .5 midi A0 40 7F run .2 midi A0 40 00 run 1)
(( hard > 1.3 * soft && other == rest && key > 1.3 * rest && all == key && wheel == key && gone < 1.05 * rest )) &&
  echo "ok   touch: struck $soft $hard, resting $rest, pressed $key" || { echo "FAIL touch: $soft $hard, $rest $other, $key $all $wheel, $gone"; exit 1; }
one=(set 'II Level=0' set 'II After Level=0' set 'II Initial Level=0' set 'Voice Spread=0' set 'I LPF=0.3' set 'I After Level=0' set 'I After Brilliance=0')
# the ribbon counts from where the finger goes down, whichever place that is, and lets go again; the wheel bends
bent '2[12]?-2[12]? 26?-26? 2[12]?-2[12]? ' $one run .3 run .5 hold 500 453 50 0 run .3 run .5 drop run 1 run .5
bent '2[12]?-2[12]? 17?-17? 2[12]?-2[12]? ' $one run .3 run .5 hold 700 453 -50 0 run .3 run .5 drop run 1 run .5
bent '2[12]?-2[12]? 24[67]-24[67] ' $one run .3 run .5 midi E0 7F 7F run .3 run .5
# sliders, levers that go down for more, buttons, a rocker
expect 'I LPF = 0.[89]*' open drag 708 140 -22 get 'I LPF'
expect 'Sub Osc VCO = 0.[3-7]*' open drag 412 347 20 get 'Sub Osc VCO'
expect 'Tone I = 2.0000' open click 651 347 get 'Tone I'
expect 'Tone II = 2.0000' open click 651 379 get 'Tone II'
expect 'Tremolo/Chorus = 1.0000' open click 268 631 get 'Tremolo/Chorus'
# the lid opens on the memories, which take the place of the panels' sliders
expect 'I LPF = 0.5000' open click 183 276 drag 708 140 -22 get 'I LPF'
host open click 183 276 shot target/check/twiny77_lid.png
host open hold 320 640 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey fader waits until it reaches the control
expect 'Volume = 0.7000' open midi BF 0D 10 run .1 click 700 40 get Volume
expect 'Volume = 0.7[5-9]*' open midi BF 0D 10 run .1 midi BF 0D 62 run .1 click 700 40 click 700 40 get Volume
# a patch, as in the manual's picture
host open ctl '{"cmd":"patch","name":"lean in"}' midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1 shot target/check/twiny77.png
}
monok78() {
use Mono-K78 Mo78
hot=(set 'VCO 2 Level=1' set 'High-Pass Peak=1' set 'Low-Pass Peak=1')
host $hot midi 90 30 64 run 1 state
host $hot ctl '{"cmd":"cables","plug":["mg_tri > vca_in","vca > total","signal > ext","white > hp_freq"]}' midi 90 30 64 run 1 run 4 | tail -1   # what it costs
expect 'Low-Pass Cutoff = 0.8[0-4]*' open drag 510 112 -30 get 'Low-Pass Cutoff'
expect 'VCO 2 Wave Form = 3.0000' open click 230 88 get 'VCO 2 Wave Form'
expect 'VCO 1 Scale = 0.0000' open click 51 280 get 'VCO 1 Scale'
expect 'Filter Type = 1.0000' open click 160 543 get 'Filter Type'
# the switch by the keys grounds its jack while it is down
pushed=(open ctl '{"cmd":"cables","plug":["button > trig"]}' midi 90 30 64 midi 80 30 0 run 1)
[[ $(host $pushed run .3 | tail -1) == *'peak 0.0000'* ]] && host $pushed hold 150 694 0 0 run .3 | tail -1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   momentary switch" || { echo "FAIL momentary switch"; exit 1; }
# cables, dragged from jack to jack: from either end; a second plug takes the place of the first; an input's plug is moved or taken out; and
# two outputs, or a jack and nothing, are not joined
cables() { local want="$1"; shift; local got=$(host open "$@" ctl '{"cmd":"cables"}' | grep -o '"cables":\[[^]]*\]' | tail -1)
  [[ $got == "\"cables\":[$want]" ]] && echo "ok   cables: $got" || { echo "FAIL cables: wanted $want, got $got"; exit 1; }; }
plug=(pull 881 216 61 -81)
cables '"mg_tri > freq"' $plug
cables '"mg_tri > freq"' pull 942 135 -61 81
cables '"sh > freq"' $plug pull 967 340 -25 -205
cables '"mg_tri > lp_freq"' $plug pull 942 135 152 0
cables '' $plug pull 942 135 0 100
cables '' pull 881 216 86 124 pull 881 216 0 60
# they are saved with the project, and a damaged one leaves them alone
wired=(ctl '{"cmd":"cables","plug":["mg_tri > vca_in","vca > total","signal > ext"]}')
host $wired midi 90 30 64 run .5 state
cables '"vca > total","signal > ext","mg_tri > vca_in"' $wired ctl '{"cmd":"cables","plug":["mg_tri > nowhere"]}'
# nothing sounds before the first key, though the amplifier is held open; then it goes on without one
drone=(ctl '{"cmd":"cables","plug":["button > gain"]}')
[[ $(host $drone run 1) == *'peak 0.0000'* ]] && echo "ok   silent until a key" || { echo "FAIL it drones by itself"; exit 1; }
host $drone midi 90 30 64 run .5 midi 80 30 0 run 1 run .5 | tail -1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   a cable holds it open" || { echo "FAIL the drone stops"; exit 1; }
# the wheel bends until its jack is in use
bent '2[12]?-2[12]? 24[67]-24[67] 2[12]?-2[12]? ' run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
bent '2[12]?-2[12]? 2[12]?-2[12]? ' ctl '{"cmd":"cables","plug":["wheel > lp_freq"]}' run .3 run .5 midi E0 7F 7F run .3 run .5
host open hold 300 680 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey knob waits until it reaches the cutoff
expect 'Low-Pass Cutoff = 0.7*' open midi BF 17 10 run .1 midi BF 17 60 run .1 click 700 20 click 700 20 get 'Low-Pass Cutoff'
# a project from before the external signal processor sounds as the same settings do now, and has its cables
old=(load plugins/monok78/before-external.aupreset); play=(midi 90 30 64 run 1 midi 80 30 0 midi 90 37 64 run 1)
cables '"vca > total","signal > ext","sh > hp_freq","mg_rect > clock","white > sh_in","mg_tri > vca_in"' $old
host $old run .1 $play raw target/check/monok78_old.raw > /dev/null
host set 'VCO 1 Wave Form=2' set 'VCO 2 Level=.7' set 'Low-Pass Peak=.8' set 'Low-Pass Cutoff=.45' set 'Filter Type=1' set 'FX Echo=1' set 'EG 1 Delay=.3' \
  ctl '{"cmd":"cables","plug":["mg_tri > vca_in","vca > total","signal > ext","white > sh_in","mg_rect > clock","sh > hp_freq"]}' save target/check/monok78.aupreset > /dev/null
host load target/check/monok78.aupreset run .1 $play raw target/check/monok78_new.raw > /dev/null
cmp target/check/monok78_old.raw target/check/monok78_new.raw && echo "ok   an old project" || { echo "FAIL an old project sounds different"; exit 1; }
# the external signal processor: its knobs, its switch, and its jacks
expect 'Signal Level = 0.8*' open drag 891 475 -20 get 'Signal Level'
expect 'Threshold Level = 0.[67]*' open drag 1155 475 20 get 'Threshold Level'
expect 'Pitch Follow = 1.0000' open click 392 543 get 'Pitch Follow'
cables '"signal > esp_in"' pull 1288 62 -408 357
cables '"esp_trig > trig"' pull 1292 419 -43 -141
cables '"esp_env > gain"' pull 1251 419 -103 -284
host ctl '{"cmd":"cables","plug":["signal > esp_in","esp_cv > vco2_cv","esp_amp > ext","esp_env > hp_freq","esp_filter > total"]}' set 'VCO 2 Level=1' midi 90 30 64 run 1 state
# the second Audio Unit goes on a track, whose sound plays it at its own pitch, and goes through its filters; it is silent when the track is
for SUB in aufx:Mi78@1 aufx1:Mi78@1 aufx11:Mi78@1; do
  through '*peak 0.[0-9]*[1-9] * pitch 2[12]?.? to 2[12]?.? Hz*' tone 220 .2 set 'Low-Pass Cutoff=.4' run 1 run .5
  through '*peak 0.0000 *' run 1
  through '*peak 0.0000 *' ctl '{"cmd":"cables","plug":["button > gain"]}' run 1
  through '*peak 0.0000 *' tone 220 .2 ctl '{"cmd":"cables","plug":["button > gain"]}' run 1 tone 220 0 run 1 run 1
  through '*peak 0.[0-9]*[1-9] * pitch 2[12]?.? to 2[12]?.? Hz*' tone 220 .2 set 'VCO 1 Level=0' ctl '{"cmd":"cables","plug":["button > gain","esp_amp > ext"]}' run 1 run .5
done
SUB=aufx:Mi78@1
host tone 220 .2 set 'Pitch Follow=1' set 'Low Cut Freq=.2' ctl '{"cmd":"cables","plug":["esp_env > lp_freq"]}' run 1 state
host open hold 300 680 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL the panel key of the Insert is silent"; exit 1; }
host open ctl '{"cmd":"patch","name":"second player"}' tone 220 .3 run 1 shot target/check/monok78_insert.png
SUB=Mo78
# a patch, as in the manual's picture
host open ctl '{"cmd":"patch","name":"late arrival"}' $wired midi 90 40 64 run 1 shot target/check/monok78.png
}
gride71() {
use Grid-E71 Gd71
host midi 90 3c 64 run 1 state
holes=(); for r in out1 out2 osc1 osc2 osc3_sq osc3_ramp noise key_pitch key_touch filter trapezoid envelope ring reverb stick_x stick_y; do
  for c in ch1 meter ch2 env_in ring_a ring_b reverb_in filter_in osc1_freq osc2_freq osc3_freq decay_cv mix_cv filter_freq level1_cv level2_cv; do holes+="\"$r > $c\""; done; done
host ctl "{\"cmd\":\"cables\",\"plug\":[${(j:,:)holes}]}" midi 90 3c 64 run 1 run 2 | tail -1   # what all 256 pins cost
# pins: put in by a click, taken out by another, in the colour that was picked from the store
pins() { local want="$1"; shift; local got=$(host open ctl '{"cmd":"patch","name":"bare","values":{},"cables":[]}' "$@" ctl '{"cmd":"cables"}' | grep -o '"cables":\[[^]]*\]' | tail -1)
  [[ $got == "\"cables\":[$want]" ]] && echo "ok   pins: $got" || { echo "FAIL pins: wanted $want, got $got"; exit 1; }; }
pins '"osc2 > ch1"' click 657 328
pins '' click 657 328 click 657 328
pins '"osc2 > ch1 red"' click 774 541 click 657 328
pins '"noise > filter_in green"' click 848 541 click 762 373
# the pins are saved with the project
host ctl '{"cmd":"cables","plug":["noise > ch1 green","osc3_sq > osc1_freq red"]}' midi 90 3c 64 run .5 state
# a new one makes a sound at once; a drone is silent until a key, goes on after it, and loading another patch stops it
drone=(open ctl '{"cmd":"patch","name":"north pier"}')
quiet() { local what="$1"; shift; [[ $(host "$@" | tail -1) == *'peak 0.0000'* ]] && echo "ok   $what" || { echo "FAIL $what"; exit 1; }; }
loud() { local what="$1"; shift; host "$@" | tail -1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   $what" || { echo "FAIL $what"; exit 1; }; }
quiet "a drone is silent until a key" $drone run 2
loud "it goes on after the key" $drone midi 90 3c 64 run .5 midi 80 3c 0 run 3 run .5
quiet "another patch stops it" $drone midi 90 3c 64 run 1 midi 80 3c 0 run .1 ctl '{"cmd":"patch","name":"engine room"}' run 1 run 1
loud "ATTACK starts it" $drone run 1 click 1196 527 run 1
loud "PLAY starts it" $drone run 1 click 350 616 run 1
expect 'Joystick Up = 0.8*' open drag 1083 531 -20 get 'Joystick Up'
expect 'Meter = 1.0000' open click 294 78 get Meter
expect 'Sequencer = 1.0000' open click 294 616 get Sequencer
expect 'Sequencer = 0.0000' open click 350 616 click 350 616 get Sequencer
loud "panel key" open hold 595 728 0 0 run .3
# a Launchkey knob waits until it reaches the filter's frequency
expect 'Filter Frequency = 0.75*' open midi BF 18 10 run .1 midi BF 18 60 run .1 click 700 20 click 700 20 get 'Filter Frequency'
host open ctl '{"cmd":"patch","name":"vortex swirl"}' midi 90 3c 64 run 1.2 shot target/check/gride71.png
}
deske71() {
use Desk-E71 Dk71
host midi 90 3c 64 run 1 state
bare='{"cmd":"patch","name":"bare","values":{},"cables":[],"sequence":""}'
# what every pin there is costs
all=$(host ctl '{"cmd":"cables"}' | python3 -c '
import json, sys
jacks = json.loads(next(l for l in sys.stdin if l.startswith("ctl "))[4:])["jacks"]
print(json.dumps({"cmd": "cables", "plug": [o["id"] + " > " + i["id"] for o in jacks if o["out"] for i in jacks if not i["out"] and i["board"] == o["board"]]}))')
[[ $(grep -o '>' <<< $all | wc -l) -eq 5488 ]] && echo "ok   5488 holes" || { echo "FAIL the matrices have other holes"; exit 1; }
host ctl $all midi 90 3c 64 run 1 run 1 | tail -1
# 600 of them and a full sequencer are as they were in a new instance
big=$(python3 -c '
import json, sys
print(json.dumps({"cmd": "patch", "name": "big", "values": {}, "cables": json.loads(sys.argv[1])["plug"][::9][:600],
                  "sequence": ", ".join(f"{i % 3 + 1} {i * 31} {i * 31 + 20} {i % 64} {63 - i % 64}" for i in range(256))}))' $all)
what() { grep -o '"cables":\[[^]]*\]\|"notes":"[^"]*"' | sort | shasum; }
is=$(host ctl $big ctl '{"cmd":"cables"}' ctl '{"cmd":"sequence"}' save target/check/deske71.plist)
[[ $(grep -o ' > ' <<< $is | wc -l) -eq 600 && $(grep -o '"notes":.*' <<< $is | tr , '\n' | grep -c '[0-9] [0-9]') -eq 256 ]] || { echo "FAIL a large patch was not taken whole"; exit 1; }
was=$(what <<< $is)
now=$(host load target/check/deske71.plist run .1 ctl '{"cmd":"cables"}' ctl '{"cmd":"sequence"}' | what)
[[ $was == $now && $was != $(what < /dev/null) ]] && echo "ok   600 pins and 256 events are kept" || { echo "FAIL a large project changed"; exit 1; }
# pins: in by a click, out by another, in the colour that was picked
pins() { local want="$1"; shift; local got=$(host open ctl $bare "$@" ctl '{"cmd":"cables"}' | grep -o '"cables":\[[^]]*\]' | tail -1)
  [[ $got == "\"cables\":[$want]" ]] && echo "ok   pins: $got" || { echo "FAIL pins: wanted $want, got $got"; exit 1; }; }
pins '"osc1_ramp > filter1_in"' click 330 19 click 375 300
pins '' click 330 19 click 375 300 click 375 300
pins '"osc1_ramp > filter1_in green"' click 330 19 click 1117 80 click 375 300
# the search finds a row on the other page and turns to it
pins '"osc12_tri > filter1_freq"' click 330 19 click 1165 53 type 'osc 12 tri' click 1100 127 click 396 282
# an event drawn with the mouse
got=$(host open ctl $bare click 547 19 click 300 400 ctl '{"cmd":"sequence"}' | grep -o '"notes":"[^"]*"' | tail -1)
[[ $got == '"notes":"1 '* ]] && echo "ok   event: $got" || { echo "FAIL a click drew $got"; exit 1; }
# a new one makes a sound at once; a drone and a sequence are silent until a touch, go on after it, and loading another patch stops them
quiet() { local what="$1"; shift; [[ $(host "$@" | tail -1) == *'peak 0.0000'* ]] && echo "ok   $what" || { echo "FAIL $what"; exit 1; }; }
loud() { local what="$1"; shift; host "$@" | tail -1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   $what" || { echo "FAIL $what"; exit 1; }; }
for name in "time room" "long playing"; do
  own=(open ctl "{\"cmd\":\"patch\",\"name\":\"$name\"}")
  quiet "$name is silent until a key" $own run 2
  loud "$name goes on after it" $own midi 90 3c 64 run .5 midi 80 3c 0 run 3 run .5
  quiet "another patch stops $name" $own midi 90 3c 64 run 1 midi 80 3c 0 run .1 ctl '{"cmd":"patch","name":"slow lantern"}' run 1 run 1
done
loud "the song starts a sequence that goes by it" ctl '{"cmd":"patch","name":"long playing"}' run .6 play 0 run 1
# RECORD is off in a project that was saved with it on, and one press takes keys down
rec='{"cmd":"cables","plug":["upper_pitch > seq_ace_in","upper_gate > seq_key_in"]}'
host open ctl $bare ctl $rec run .6 shot target/check/deske71_rec.png click 917 463 get 'Sequencer Record' save target/check/deske71_rec.plist | grep -q 'Record = 1' || { echo "FAIL RECORD can't be pressed"; exit 1; }
got=$(host open load target/check/deske71_rec.plist run .6 get 'Sequencer Record' shot target/check/deske71_rec.png click 917 463 click 813 463 midi 90 3c 64 run .5 midi 80 3c 0 run .3 ctl '{"cmd":"sequence"}')
[[ $got == *'Record = 0.0000'*'"notes":"1 '* ]] && echo "ok   RECORD" || { echo "FAIL RECORD after a load: $got"; exit 1; }
loud "an envelope's START" open run .6 click 68 198 run .5
loud "REVERSE" open ctl '{"cmd":"patch","name":"long playing"}' run 1 click 760 463 run 1
loud "panel key" open hold 595 728 0 0 run .3
expect 'Left Joystick Up = 0.*[1-9]*' open drag 616 494 -20 get 'Left Joystick Up'
for page in 330 440 547; do host open ctl '{"cmd":"patch","name":"long playing"}' click $page 19 midi 90 3c 64 run 2 shot target/check/deske71_$page.png; done
host open ctl '{"cmd":"patch","name":"long playing"}' midi 90 3c 64 run 2 shot target/check/deske71.png
}
digiy83() {
use Digi-Y83 Dg83
# sixteen voices, as the original computes them and clean
all16=(); for n in 24 28 2b 30 34 37 3c 40 43 48 4c 4f 54 58 5b 60; do all16+=(midi 90 $n 64); done
host $all16 run 1 state
host set Sound=1 $all16 run 1
# the 32 buttons play the synth's own voices; EDIT gives them the functions printed above them, and the slider sets the value
expect 'Algorithm = 6.0000' open click 723 166 get Algorithm
expect 'OP1 Rate 2 = 50.0000' open click 265 232 click 799 232 click 799 232 drag 134 162 38 get 'OP1 Rate 2'
expect 'OP2 Amp Sens = 1.0000' open click 265 232 click 379 166 click 1217 166 click 217 232 get 'OP2 Amp Sens'
expect 'Poly/Mono = 1.0000' open click 379 232 click 685 166 click 217 232 get 'Poly/Mono'
# a voice stored in the cartridge's second place is still there after another one was played; without a cartridge there is nothing
expect 'Algorithm = 6.0000' open click 723 166 click 265 166 click 685 166 click 303 232 click 647 166 click 341 232 click 685 166 get Algorithm
expect 'Algorithm = 0.0000' open click 341 232 click 685 166 get Algorithm
# COMPARE brings the stored voice back for a while; the next button goes on from the edited one, and another voice replaces both
edit=(click 723 166 click 265 232 click 1027 232 click 179 232 run .1 click 179 232 run .1)
expect 'OP1 Output = 97.0000' open $edit get 'OP1 Output'
expect 'OP1 Output = 99.0000' open $edit click 265 232 run .1 get 'OP1 Output'
expect 'OP1 Output = 96.0000' open $edit click 265 232 run .1 click 179 232 run .1 get 'OP1 Output'
expect 'Algorithm = 4.0000' open $edit click 265 232 run .1 click 514 234 click 100 95 run .1 click 379 232 run .1 get Algorithm
# a file with a wrong end is refused and says why
host ctlbad '{"cmd":"load","file":"f0430900200000"}' | grep -q '"ok":false' && echo "ok   a broken file is refused" || { echo "FAIL a broken file was taken"; exit 1; }
# the pitch wheel, and the pressure of the keys, which the host's wrapper sends as something else
bent '220-220 24[67]-24[67] 220-220 ' run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
bent '220-220 2[01]?-2[23]? 220-220 ' run .3 run .5 midi D0 7F 00 run .3 run .5 midi D0 00 00 run .3 run .5
host open hold 300 420 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# the drawer makes the window taller, and its boxes work
expect 'OP1 Coarse = 1[0-9].0000' open click 1288 251 run .1 drag 85 711 -60 get 'OP1 Coarse'
host open click 647 166 midi 90 30 64 midi 90 37 64 midi 90 40 64 shot target/check/digiy83_folded.png click 1288 251 run .1 shot target/check/digiy83.png
}
hybridr87() {
use Hybrid-R87 Hy87
# all 32 partials, sixteen voices of one tone and eight of both, as the original computes them and clean
all16=(); for n in 24 28 2b 30 34 37 3c 40 43 48 4c 4f 54 58 5b 60; do all16+=(midi 90 $n 64); done
for sound in 0 1; do for mode in 0 1; do for s in 1 6; do
  host set Sound=$sound set "Key Mode=$mode" set "Upper Structure=$s" set "Lower Structure=$s" set 'U2 On=1' set 'L2 On=1' $all16 run 1 state
done; done; done
# a patch by its bank and number (values are counted from 0 here); the edit buttons, a group, a page, and a value by the ten keys, by INCREMENT and by a drag on the display
expect 'Upper Structure = 1.0000' open click 476 194 click 876 194 get 'Upper Structure'
expect 'Upper Structure = 5.0000' open click 994 137 click 994 87 get 'Upper Structure'
edit=(open click 734 155 click 520 194)
expect 'U1 TVF Env T2 = 42.0000' $edit click 947 194 click 675 102 click 994 112 click 1036 137 click 1078 162 get 'U1 TVF Env T2'
expect 'U1 TVF Cutoff = 81.0000' $edit click 924 137 get 'U1 TVF Cutoff'
expect 'U1 TVF Cutoff = [89]?.0000' $edit drag 590 102 -30 get 'U1 TVF Cutoff'
expect 'Upper Fine Tune = 43.0000' open click 479 155 click 994 162 click 994 87 click 1078 162 get 'Upper Fine Tune'
# COPY, and UNDO
expect 'L1 TVF Cutoff = 81.0000' $edit click 924 137 click 856 112 run .1 get 'L1 TVF Cutoff'
expect 'L1 TVF Cutoff = 80.0000' $edit click 924 137 click 856 112 run .1 click 856 137 run .1 get 'L1 TVF Cutoff'
# COMPARE brings the patch back as it was, and then the edited one
edited=(open click 476 194 click 876 194 run .1 click 734 155 click 698 194 click 924 162 run .1 click 856 87 run .1)
expect 'Upper Structure = 1.0000' $edited get 'Upper Structure'
# UNDO brings back the patch before, and its name for COMPARE
expect 'Upper Structure = 1.0000' open click 476 194 click 876 194 run .1 click 406 162 run .1 click 856 137 run .1 get 'Upper Structure'
# a click on an empty place of the display, or on it while comparing, changes nothing
expect 'Lower Fine Tune = 50.0000' open click 784 155 click 924 194 drag 756 102 -30 get 'Lower Fine Tune'
expect 'U1 TVF Cutoff = 81.0000' $edit click 924 137 run .1 click 856 87 run .1 click 590 102 run .1 get 'U1 TVF Cutoff'
# WRITE needs a bank as well as a number
expect 'Upper Structure = 2.0000' open click 476 194 click 876 194 run .1 click 924 112 click 876 194 click 384 194 click 476 194 click 842 194 run .1 click 424 194 click 476 194 click 876 194 run .1 get 'Upper Structure'
# a patch written to the card's second place is still there after another; without a card there is nothing
expect 'Upper Structure = 1.0000' open click 476 194 click 876 194 run .1 click 924 112 click 476 194 click 876 194 click 384 194 click 476 194 click 842 194 run .1 click 424 194 click 476 194 click 876 194 run .1 get 'Upper Structure'
expect 'Upper Structure = 0.0000' open click 424 194 click 476 194 click 876 194 run .1 get 'Upper Structure'
host ctlbad '{"cmd":"load","file":"f0410014120000002400f7"}' | grep -q '"ok":false' && echo "ok   a broken file is refused" || { echo "FAIL a broken file was taken"; exit 1; }
# the stick moves both balances, the buttons and the volume by the keys, the lever
expect 'Upper Partial Balance = 7?.0000' open pull 326 124 12 0 get 'Upper Partial Balance'
expect 'Tone Balance = 7?.0000' open pull 326 124 0 -12 get 'Tone Balance'
expect 'Chase = 1.0000' open click 118 312 get Chase
expect 'Sound = 1.0000' open click 118 284 get Sound
one=(set 'U1 WG Wave=0' set 'U1 WG Pulse Width=0' set 'U1 TVF Cutoff=50' set 'Reverb Balance=0')
bent '2(19|20)-220 24[67]-24[67] 2(19|20)-220 ' $one run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
bent '2(19|20)-220 24[67]-24[67] 2(19|20)-220 ' $one run .3 run .5 hold 86 428 60 0 run .3 run .5 drop run .3 run .5
host open hold 300 420 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey fader and a knob wait until they reach what they set
expect 'U1 TVA Level = 7[0-9].0000' open midi BF 05 10 run .1 midi BF 05 60 run .1 click 700 20 click 700 20 get 'U1 TVA Level'
expect 'Tone Balance = 50.0000' open midi BF 15 10 run .1 click 700 20 get 'Tone Balance'
# the drawer makes the window taller, its boxes work, and it shows the other tone
expect 'U1 TVF Cutoff = [89]?.0000' open click 406 137 run .1 drag 326 577 -8 get 'U1 TVF Cutoff'
expect 'L1 TVF Cutoff = [89]?.0000' open click 406 137 click 406 112 run .1 drag 326 577 -8 get 'L1 TVF Cutoff'
host open click 476 194 click 842 194 midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1 shot target/check/hybridr87_folded.png click 406 137 run .1 shot target/check/hybridr87.png
}
bassr81() {
use Bass-R81 Ba81
host set Mode=1 set 'Step 1 Time=1' set 'Step 2 Time=1' set 'Step 2 Accent=1' set 'Step 2 Slide=1' set 'Step 3 Time=2' midi 90 24 64 run 1 state
expect 'Cut Off Freq = 0.5*' open drag 447 73 -30 get 'Cut Off Freq'
expect 'Waveform = 1.0000' open click 178 62 get Waveform
expect 'Mode = 2.0000' open click 588 247 get Mode
expect 'Step = 0.0000' open click 300 205 get Step
# how late its notes start is reported unless REPORT LATENCY is off; the host hears of a change while it plays; and a patch leaves it alone
got=$(host run .1 info set 'Report Latency=0' midi 90 24 64 run .3 info set 'Report Latency=1' run .3 info | sed -n 's/^latency \(.*\) samples/\1/p; s/^told of another \(.*\) times/\1/p' | tr '\n' ' ')
[[ $got == '720 0 12 1 720 2 ' ]] && echo "ok   latency" || { echo "FAIL latency: $got"; exit 1; }
expect 'Report Latency = 0.0000' open click 234 62 click 1163 48 run .1 get 'Report Latency'
expect 'Run = 1.0000' open click 90 451 get Run
expect 'Run = 0.0000' open click 90 451 click 90 451 get Run
# writing: in PITCH MODE a key writes its note and goes on; TIME MODE makes a tie; accents and slides go to the step that is chosen
expect 'Step 2 Note = 2.0000' open click 207 373 click 297 451 click 363 451 get 'Step 2 Note'
expect 'Step 2 Time = 1.0000' open click 207 373 click 297 451 click 363 451 get 'Step 2 Time'
expect 'Step 2 Time = 2.0000' open click 1013 357 click 820 451 click 884 451 get 'Step 2 Time'
expect 'Step 3 Slide = 1.0000' open click 347 505 click 1013 451 get 'Step 3 Slide'
expect 'Step 3 Accent = 1.0000' open click 347 505 click 949 451 get 'Step 3 Accent'
# PATTERN CLEAR asks once more, and only if nothing else is pushed in between
wrote=(click 207 373 click 363 451)
expect 'Step 1 Note = 2.0000' open $wrote click 90 373 get 'Step 1 Note'
expect 'Step 1 Note = 2.0000' open $wrote click 90 373 click 183 451 click 90 373 get 'Step 1 Note'
expect 'Step 1 Note = 0.0000' open $wrote click 90 373 click 90 373 get 'Step 1 Note'
# the drawer's grid: a cell is a note, the same cell again a rest
expect 'Step 1 Note = 7.0000' open click 1069 92 run .1 click 140 677 get 'Step 1 Note'
expect 'Step 1 Time = 1.0000' open click 1069 92 run .1 click 140 677 get 'Step 1 Time'
expect 'Step 1 Time = 0.0000' open click 1069 92 run .1 click 140 677 click 140 677 get 'Step 1 Time'
expect 'Steps = 1[0-5].0000' open click 1069 92 run .1 drag 1132 634 20 get Steps
# the song starts the pattern: A3 C4 (rest) G3 in eighths, over four steps, which the host counts from 0; a held key moves it, from C1
line=(set Resonance=0 set 'Env Mod=0' set 'Cut Off Freq=0.8' set Step=0 set Steps=3 set 'Step 1 Note=9' set 'Step 1 Octave=1' set 'Step 1 Time=1'
  set 'Step 2 Note=12' set 'Step 2 Octave=1' set 'Step 2 Time=1' set 'Step 4 Note=7' set 'Step 4 Octave=1' set 'Step 4 Time=1')
row() { local want="$1"; shift; local a=() i; for ((i = 0; i < 5; i++)); do a+=(run .02 run .06 run .1333); done
  local got=$(host tempo 140.625 "$@" $a | sed -n 's/^run 0.06.*peak \([^ ]*\).*pitch \(.*\)\.. to \(.*\)\.. Hz.*/\1 \2/p' | awk '{print ($1 < 0.0005) ? "-" : $2}' | tr '\n' ' ')
  [[ $got == ${~want} ]] && echo "ok   pattern: $got" || { echo "FAIL pattern: wanted $want, got $got"; exit 1; }; }
row '2[12]? 2[56]? - 19? 2[12]? ' $line set Mode=2 play 0
row '- - - - - ' $line set Mode=2
row '29? 34? - 26? 29? ' $line set Mode=2 play 0 midi 90 29 40
host $line set Mode=1 midi 90 24 40 run 1 midi 80 24 0 run 1 run .5 | tail -1 | grep -q 'peak 0.0000' && echo "ok   the key ends it" || { echo "FAIL it goes on"; exit 1; }
# keys that overlap slide; the pitch wheel
bent '2[12]?-2[12]? 24[67]-24[67] 2[12]?-2[12]? ' run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
host open hold 297 451 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey knob waits until it reaches the cutoff
expect 'Cut Off Freq = 0.7*' open midi BF 15 10 run .1 midi BF 15 60 run .1 click 700 40 click 700 40 get 'Cut Off Freq'
# a patch while it plays, as in the manual's pictures
host open ctl '{"cmd":"patch","name":"first light"}' midi 90 24 64 run .9 shot target/check/bassr81.png
host open ctl '{"cmd":"patch","name":"hot wire"}' click 1069 92 run .1 midi 90 24 64 run .9 shot target/check/bassr81-pattern.png
}
# finer steps, chosen by QUALITY or by the host for a bounce, as Logic asks for one: without a new start, and whatever QUALITY says. "$@" plays something
finer() { local d=target/check/$j-finer; mkdir -p $d
  host "$@" run .3 raw $d/live > /dev/null; host set Quality=1 "$@" run .3 raw $d/fine > /dev/null
  host offline 1 "$@" run .3 raw $d/ahead > /dev/null; host offline 1 set Quality=1 "$@" run .3 raw $d/both > /dev/null
  host offline 1 offline 0 "$@" run .3 raw $d/again > /dev/null
  cmp -s $d/ahead $d/both && cmp -s $d/live $d/again && ! cmp -s $d/live $d/fine && ! cmp -s $d/live $d/ahead && ! cmp -s $d/fine $d/ahead && [[ -s $d/live ]] \
    && echo "ok   finer steps" || { echo "FAIL finer steps"; exit 1; }; }
drumk79() {
use Drum-K79 Dr79
host set 'Rhythm=6' set 'Bass Drum Decay=0.8' set 'Last Step=11' set 'Steps A Bass Drum=17' set 'Steps Fill Snare Drum=65535' midi 90 24 64 run 1 state
expect 'Bass Drum Decay = 0.6*' open drag 150 172 -20 get 'Bass Drum Decay'
# the sixteen buttons and the three coloured ones
expect 'Rhythm = 8.0000' open click 110 564 get Rhythm
expect 'Variation = 2.0000' open click 618 585 get Variation
expect 'Plays = 1.0000' open click 881 97 get Plays
expect 'Run = 0.0000' open click 1044 620 click 1044 620 get Run
expect 'Auto Fill = 3.0000' open click 1103 97 get 'Auto Fill'
# the drawer: a cell puts a stroke in and takes it out, WRITE chooses the pattern, CLEAR empties it once it has been pushed twice
expect 'Steps A Bass Drum = 17.0000' open click 620 31 run .1 click 268 839 click 467 839 get 'Steps A Bass Drum'
expect 'Steps A Bass Drum = 1.0000' open click 620 31 run .1 click 268 839 click 467 839 click 467 839 get 'Steps A Bass Drum'
expect 'Steps Fill Closed Hi-Hat = 32768.0000' open click 620 31 run .1 click 186 757 click 1012 992 get 'Steps Fill Closed Hi-Hat'
expect 'Steps A Bass Drum = 1.0000' open click 620 31 run .1 click 268 839 click 270 760 get 'Steps A Bass Drum'
expect 'Steps A Bass Drum = 0.0000' open click 620 31 run .1 click 268 839 click 270 760 click 270 760 get 'Steps A Bass Drum'
# another patch leaves OUTPUTS, START BY, KEY TOUCH and QUALITY alone, but not the rest
expect 'Outputs = 1.0000' open set Outputs=1 click 1143 31 run .1 get Outputs
expect 'Start = 1.0000' open set Start=1 click 1143 31 run .1 get Start
expect 'Key Touch = 1.0000' open set 'Key Touch=1' click 1143 31 run .1 get 'Key Touch'
expect 'Quality = 1.0000' open click 1120 226 click 1143 31 run .1 get Quality
expect 'Accent = 0.[358]*' open set Accent=0 click 1143 31 run .1 get Accent
# at this tempo a sixteenth is 20 blocks: which of the first six steps start a stroke
own=(set Plays=1 set 'Closed Hi-Hat Decay=0' set 'Steps A Closed Hi-Hat=5')
strokes() { local want="$1"; shift; local a=() i; for ((i = 0; i < 6; i++)); do a+=(run .10666); done
  local got=$(host tempo 140.625 $own "$@" $a | sed -n 's/^run 0.11.*peak \([^ ]*\).*/\1/p' | awk '{printf ($1 < 0.02) ? "-" : "x"}')
  [[ $got == $want ]] && echo "ok   steps: $got" || { echo "FAIL steps: wanted $want, got $got"; exit 1; }; }
strokes x-x--- set Start=1 play 0
strokes ------ set Start=1
strokes ------ play 0
strokes x-x--- set 'Tempo=0.387019' set Run=1       # its own tempo while the song stands still
strokes x-x--- play 4 midi 90 18 64
strokes x-xx-x set Start=1 set 'Last Step=2' play 0          # the host counts the last step from 0
# a rhythm needs no steps; an output for each drum
loud() { host "$@" | sed -n 's/^run.*peak \([^ ]*\).*/\1/p' | tail -1; }
[[ $(loud run .5) == 0.0000 && $(loud set Run=1 run .5) == 0.[1-9]* ]] && echo "ok   a rhythm" || { echo "FAIL no rhythm, or one before START"; exit 1; }
[[ $(host info | grep '^outputs') == 'outputs 11' ]] && echo "ok   11 outputs" || { echo "FAIL outputs"; exit 1; }
[[ $(loud midi 90 24 64 run .3) == 0.[1-9]* && $(loud hear 1 midi 90 24 64 run .3) == 0.0000 && $(loud set Outputs=1 midi 90 24 64 run .3) == 0.0000 \
  && $(loud set Outputs=1 hear 1 midi 90 24 64 run .3) == 0.*[1-9]* && $(loud set Outputs=1 hear 10 midi 90 24 64 run .3) == 0.0000 ]] && echo "ok   outputs" || { echo "FAIL outputs"; exit 1; }
finer midi 90 26 64
# a name on the panel plays its drum; a Launchkey knob waits until it reaches the control
host open click 150 76 run .1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel name" || { echo "FAIL panel name is silent"; exit 1; }
expect 'Bass Drum Tune = 0.5000' open midi BF 15 10 run .1 click 1000 300 get 'Bass Drum Tune'
# the control socket takes a row of steps as text
host open ctl '{"cmd":"set","values":{"cb_2":"x..x"}}' run .1 ctl '{"cmd":"get"}' | grep -q '"text":"x..x............","value":9.0' && echo "ok   a row as text" || { echo "FAIL a row as text"; exit 1; }
# every drum at once, for the CPU
all=(set Plays=1 set Run=1 set 'Tempo=0.3'); for r in Accent 'Bass Drum' 'Snare Drum' 'Low Tom' 'High Tom' 'Rim Shot' 'Cow Bell' Claves Cymbal 'Open Hi-Hat' 'Closed Hi-Hat'; do all+=(set "Steps A $r=65535"); done
host $all run 1
host open ctl '{"cmd":"patch","name":"plain bread"}' midi 90 18 64 run 1.05 shot target/check/drumk79.png
host open ctl '{"cmd":"patch","name":"slow giant"}' click 620 31 run .1 midi 90 18 64 run 1.2 shot target/check/drumk79-steps.png
}
drumr80() {
use Drum-R80 Dr80
host set 'Bass Drum Decay=0.8' set 'Hi Tom Sound=1' set 'Last Step=11' set 'Pattern A Bass Drum=17' set 'Fill In Snare Drum=65535' midi 90 24 64 run 1 state
expect 'Bass Drum Decay = 0.6*' open drag 387 263 -20 get 'Bass Drum Decay'
expect 'Low Tom Sound = 1.0000' open click 535 259 get 'Low Tom Sound'
expect 'Run = 0.0000' open click 116 592 click 116 592 get Run
expect 'Basic Variation = 2.0000' open click 137 508 get 'Basic Variation'
expect 'Auto Fill In = 3.0000' open click 227 202 get 'Auto Fill In'
# the step buttons write the chosen instrument into the chosen pattern, and take it out again; a click on a name chooses
expect 'Pattern A Bass Drum = 17.0000' open click 293 590 click 491 590 get 'Pattern A Bass Drum'
expect 'Pattern A Bass Drum = 1.0000' open click 293 590 click 491 590 click 491 590 get 'Pattern A Bass Drum'
expect 'Pattern A Snare Drum = 32768.0000' open click 460 331 click 1037 590 get 'Pattern A Snare Drum'
expect 'Pattern A Closed Hihat = 1.0000' open click 229 183 click 293 590 get 'Pattern A Closed Hihat'
expect 'Pattern A Low Tom = 1.0000' open click 535 331 click 293 590 get 'Pattern A Low Tom'
expect 'Low Tom Sound = 0.0000' open click 535 331 get 'Low Tom Sound'
# another kit leaves OUTPUTS, START BY and QUALITY alone, from the panel and from a script, but not the rest
expect 'Outputs = 1.0000' open set Outputs=1 set Start=1 click 1157 31 run .1 get Outputs
expect 'Start = 1.0000' open set Outputs=1 set Start=1 click 1157 31 run .1 get Start
expect 'Quality = 1.0000' open click 350 374 click 1157 31 run .1 get Quality
expect 'Pre-Scale = 2.0000' open set Pre-Scale=0 click 1157 31 run .1 get Pre-Scale
host open set Outputs=1 run .1 ctl '{"cmd":"patch","name":"rust belt"}' run .1 ctl '{"cmd":"get"}' | grep -q '"text":"Apart"' && echo "ok   a kit from a script" || { echo "FAIL a kit from a script"; exit 1; }
expect 'Fill In Bass Drum = 1.0000' open click 137 115 click 293 590 get 'Fill In Bass Drum'
# the drawer; PATTERN CLEAR empties the pattern that is written, once it has been pushed twice
expect 'Pattern A Low Tom = 4.0000' open click 500 31 run .1 click 392 809 get 'Pattern A Low Tom'
expect 'Pattern A Bass Drum = 1.0000' open click 293 590 click 98 212 get 'Pattern A Bass Drum'
expect 'Pattern A Bass Drum = 0.0000' open click 293 590 click 98 212 click 98 212 get 'Pattern A Bass Drum'
# at this tempo a sixteenth is 20 blocks: which of the first six steps start a stroke
strokes() { local want="$1"; shift; local a=() i; for ((i = 0; i < 6; i++)); do a+=(run .10666); done
  local got=$(host tempo 140.625 set 'Closed Hihat Level=1' set 'Pattern A Closed Hihat=5' "$@" $a | sed -n 's/^run 0.11.*peak \([^ ]*\).*/\1/p' | awk '{printf ($1 < 0.02) ? "-" : "x"}')
  [[ $got == $want ]] && echo "ok   pattern: $got" || { echo "FAIL pattern: wanted $want, got $got"; exit 1; }; }
strokes x-x--- set 'Start=1' play 0
strokes ------ set 'Start=1'
strokes ------ play 0
strokes x-x--- set 'Tempo=0.387019' set Run=1       # its own tempo while the song stands still
strokes x-x--- play 4 midi 90 18 64
strokes x-xx-x set Start=1 set 'Last Step=2' play 0          # the host counts the last step from 0
# a step is as loud as the same key at velocity 64, and each channel has an output
loud() { host "$@" | sed -n 's/^run.*peak \([^ ]*\).*/\1/p' | tail -1; }
[[ $(host info | grep '^outputs') == 'outputs 12' ]] && echo "ok   12 outputs" || { echo "FAIL outputs"; exit 1; }
[[ $(loud midi 90 24 64 run .3) == 0.[1-9]* && $(loud hear 1 midi 90 24 64 run .3) == 0.0000 && $(loud set Outputs=1 midi 90 24 64 run .3) == 0.0000 \
  && $(loud set Outputs=1 hear 1 midi 90 24 64 run .3) == 0.*[1-9]* && $(loud set Outputs=1 hear 11 midi 90 24 64 run .3) == 0.0000 ]] && echo "ok   outputs" || { echo "FAIL outputs"; exit 1; }
finer midi 90 26 64
# a name on the panel plays its drum; a Launchkey knob waits until it reaches the control
host open click 387 331 run .1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel name" || { echo "FAIL panel name is silent"; exit 1; }
expect 'Bass Drum Tone = 0.5000' open midi BF 15 10 run .1 click 700 30 get 'Bass Drum Tone'
# the control socket takes a row of steps as text
host open ctl '{"cmd":"set","values":{"cb_2":"x..x"}}' run .1 ctl '{"cmd":"get"}' | grep -q '"text":"x..x............","value":9.0' && echo "ok   a row as text" || { echo "FAIL a row as text"; exit 1; }
# every channel at once, for the CPU
all=(set Run=1 set 'Tempo=0.3'); for r in Accent 'Bass Drum' 'Snare Drum' 'Low Tom' 'Mid Tom' 'Hi Tom' 'Rim Shot' 'Hand Clap' 'Cow Bell' Cymbal 'Open Hihat' 'Closed Hihat'; do all+=(set "Pattern A $r=65535"); done
host $all run 1
host open ctl '{"cmd":"patch","name":"night bakery"}' midi 90 18 64 run 1.05 shot target/check/drumr80.png
host open ctl '{"cmd":"patch","name":"broken lift"}' click 500 31 run .1 midi 90 18 64 run 1.2 shot target/check/drumr80-pattern.png
}
# both sampled drum machines: a value read back after a patch, how loud the end is, and which steps of a pattern start a stroke
# after a patch the values are read from the synth itself: a host that isn't told to look again gives the old ones
says() { local want="$1"; shift; host open "$@" run .1 ctl '{"cmd":"get"}' | tail -1 | python3 -c 'import json, sys; p = {x["id"]: x["value"] for x in json.loads(sys.stdin.read()[4:])["params"]}
bad = [w for w in sys.argv[1].split() if abs(p[w.split("=")[0]] - float(w.split("=")[1])) > 1e-4]
print("FAIL wanted", *bad) if bad else print("ok  ", sys.argv[1]); sys.exit(len(bad))' "$want"; }
loud() { host "$@" | sed -n 's/^run.*peak \([^ ]*\).*/\1/p' | tail -1; }
# at this tempo a sixteenth is 20 blocks: which of the first six steps start a stroke
strokes() { local want="$1"; shift; local a=() i; for ((i = 0; i < 6; i++)); do a+=(run .10666); done
  local got=$(host tempo 140.625 set "Pattern A $hat=5" "$@" $a | sed -n 's/^run 0.11.*peak \([^ ]*\).*/\1/p' | awk '{printf ($1 < 0.02) ? "-" : "x"}')
  [[ $got == $want ]] && echo "ok   pattern: $got" || { echo "FAIL pattern: wanted $want, got $got"; exit 1; }; }
# how a pattern starts, the outputs ($1 is the congas', $2 how many there are with the mix), the drawer, and every drum at once for the CPU; `names` are the rows'
sampled() {
strokes x-x--- set 'Start By=1' play 0
strokes ------ set 'Start By=1'
strokes ------ play 0
strokes x-x--- play 4 midi 90 18 64
strokes x-xx-x set 'Start By=1' set 'Last Step=2' play 0          # the host counts the last step from 0
[[ $(host info | grep '^outputs') == "outputs $2" ]] && echo "ok   $2 outputs" || { echo "FAIL outputs"; exit 1; }
[[ $(loud midi 90 24 64 run .3) == 0.[1-9]* && $(loud hear 1 midi 90 24 64 run .3) == 0.0000 && $(loud set Outputs=1 midi 90 24 64 run .3) == 0.0000 \
  && $(loud set Outputs=1 hear 1 midi 90 24 64 run .3) == 0.*[1-9]* && $(loud set Outputs=1 hear $1 midi 90 3E 64 run .3) == 0.*[1-9]* \
  && $(loud set Outputs=1 hear 2 midi 90 24 64 run .3) == 0.0000 ]] && echo "ok   outputs" || { echo "FAIL outputs"; exit 1; }
# the lamps along the front write the bass drum, which is chosen at first, and take it out again
expect 'Pattern A Bass = 17.0000' open click 178 668 click 398 668 get 'Pattern A Bass'
expect 'Pattern A Bass = 1.0000' open click 178 668 click 398 668 click 398 668 get 'Pattern A Bass'
# the drawer; CLEAR empties the pattern that is written, once it has been pushed twice
expect 'Pattern A Snare = 4.0000' open click 1127 668 run .1 click 288 780 get 'Pattern A Snare'
expect 'Pattern A Bass = 1.0000' open click 178 668 click 1127 668 run .1 click 1122 $clear get 'Pattern A Bass'
expect 'Pattern A Bass = 0.0000' open click 178 668 click 1127 668 run .1 click 1122 $clear click 1122 $clear get 'Pattern A Bass'
local all=(set Run=1 set 'Tempo=0.3') r; for r in $names; do all+=(set "Pattern A $r=65535"); done
host $all run 1
}
drumob80() {
use Drum-Ob80 Do80
host set 'Bass Tune=0.7' set 'Last Step=11' set 'Pattern A Bass=17' set 'Fill Snare=65535' midi 90 24 64 run 1 state
expect 'Bass Level = 0.[1-7]*' open drag 80 188 40 get 'Bass Level'
expect 'Snare Tune = 0.[6-9]*' open drag 148 40 -20 get 'Snare Tune'
expect 'Run = 1.0000' open click 909 499 get Run
expect 'Run = 0.0000' open click 909 499 click 909 499 get Run
# a patch leaves the outputs and START BY alone, and nothing else
says 'bass_level=0.8 outputs=1 start=1 write=0' set 'Bass Level=0.33' set Outputs=1 set 'Start By=1' set 'Pattern Write=1' run .1 ctl '{"cmd":"patch","name":"night courier"}'
# a keyboard's fader waits until it reaches the value
expect 'Bass Level = 0.80*' open midi BF 05 10 run .1 click 700 30 get 'Bass Level'
expect 'Bass Level = 0.7*'  open midi BF 05 10 run .1 midi BF 05 7F run .1 midi BF 05 60 run .1 click 700 30 click 700 30 get 'Bass Level'
# pushing a drum's button chooses its row
expect 'Pattern A Snare = 32768.0000' open click 148 406 click 1003 668 get 'Pattern A Snare'
expect 'Pattern A Clave = 1.0000' open click 624 486 click 178 668 get 'Pattern A Clave'
# the keypad loads the patch with that number: 03
says 'tempo=104' click 1100 367 click 1161 322
# the arrows go around, from Init, which the first push loads: before it comes the last patch, and after that Init again
says 'tempo=100' click 1039 367 run .1 click 1039 367
says 'tempo=112 bass_level=0.8' set 'Bass Level=0.33' click 1039 367 run .1 click 1039 367 run .1 click 1161 367
hat='Closed Hi-Hat' clear=1036 names=(Accent Bass Snare Rimshot Claps 'Closed Hi-Hat' 'Open Hi-Hat' 'Lo Tom' 'Mid Tom' 'Hi Tom' Ride Crash Cowbell Shaker Tambourine 'Lo Conga' 'Hi Conga' Clave Timbale)
sampled 15 17
host open click 80 406 run .1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel button" || { echo "FAIL panel button is silent"; exit 1; }
host open ctl '{"cmd":"patch","name":"night courier"}' midi 90 18 64 run 1.05 shot target/check/drumob80.png
host open ctl '{"cmd":"patch","name":"night courier"}' click 1127 668 run .1 midi 90 18 64 run 1.2 shot target/check/drumob80-pattern.png
}
druml82() {
use Drum-L82 Dr82
host set 'Snare Pan=0.2' set 'Last Step=11' set 'Pattern A Bass=17' set 'Fill Snare=65535' midi 90 24 64 run 1 state
expect 'Bass Level = 0.[1-7]*' open drag 669 495 40 get 'Bass Level'
expect 'Hi Tom Tune = 0.[6-9]*' open drag 742 236 -20 get 'Hi Tom Tune'
# the pan faders have left at the top, and the cap goes where the mouse does
expect 'Bass Pan = 0.[12]*' open drag 669 349 -10 get 'Bass Pan'
expect 'Bass Pan = 0.[78]*' open drag 669 349 10 get 'Bass Pan'
# the display opens the list of patches and an arrow leaves it open: the click after it loads the second one there
says 'tempo=88' click 1040 111 run .1 click 1161 111 run .1 click 110 226
expect 'Run = 1.0000' open click 596 552 get Run
# a Launchkey MK2's PLAY and STOP, pressed and let go
expect 'Run = 1.0000' open midi B0 73 7F run .1 midi B0 73 00 run .1 click 700 30 click 700 30 get Run
expect 'Run = 0.0000' open midi B0 73 7F run .1 midi B0 73 00 run .1 click 700 30 midi B0 72 7F run .1 midi B0 72 00 run .1 click 700 30 click 700 30 get Run
# its loop button is the FILL pad while it is held, and FAST FORWARD and REWIND load the next patch and the one before (the first press gives Init)
expect 'Fill In = 1.0000' open midi B0 74 7F run .1 click 700 30 click 700 30 get 'Fill In'
expect 'Fill In = 0.0000' open midi B0 74 7F run .1 midi B0 74 00 run .1 click 700 30 click 700 30 get 'Fill In'
says 'tempo=88' midi B0 71 7F run .1 midi B0 71 00 run .1 click 700 30 midi B0 71 7F run .1 midi B0 71 00 run .1 click 700 30 midi B0 71 7F run .1 midi B0 71 00 run .1 click 700 30
says 'tempo=138' midi B0 71 7F run .1 midi B0 71 00 run .1 click 700 30 midi B0 71 7F run .1 midi B0 71 00 run .1 click 700 30 midi B0 71 7F run .1 midi B0 71 00 run .1 click 700 30 midi B0 70 7F run .1 midi B0 70 00 run .1 click 700 30
# which snare: saved with the patch, and heard from the next stroke
expect 'Snare Chip = 1.0000' open click 101 311 get 'Snare Chip'
says 'snare_chip=1' ctl '{"cmd":"patch","name":"velvet rope"}'
says 'snare_chip=0' set 'Snare Chip=1' run .1 ctl '{"cmd":"patch","name":"revolving door"}'
expect 'Bass Level = 0.78*' open midi BF 05 10 run .1 click 700 30 get 'Bass Level'
expect 'Bass Level = 0.75*'  open midi BF 05 10 run .1 midi BF 05 7F run .1 midi BF 05 60 run .1 click 700 30 click 700 30 get 'Bass Level'
# pushing a drum's button chooses its row, and PERC gives the upper ones their other drums
expect 'Pattern A Open Hihat = 1.0000' open click 219 502 click 178 668 get 'Pattern A Open Hihat'
expect 'Pattern A Tambourine = 1.0000' open click 524 586 run .1 click 219 502 click 178 668 get 'Pattern A Tambourine'
hat=Hihat clear=1002 names=(Accent Bass Snare Sidestick Claps Hihat 'Open Hihat' 'Lo Tom' 'Mid Tom' 'Hi Tom' Ride Crash Cowbell Cabasa Tambourine 'Lo Conga' 'Hi Conga')
sampled 14 15
host open click 341 586 run .1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel button" || { echo "FAIL panel button is silent"; exit 1; }
host open ctl '{"cmd":"patch","name":"revolving door"}' midi 90 18 64 run 1.05 shot target/check/druml82.png
host open ctl '{"cmd":"patch","name":"revolving door"}' click 1127 668 run .1 midi 90 18 64 run 1.2 shot target/check/druml82-pattern.png
}
tablep82() {
use Table-P82 Ta82
# eight voices with both oscillators, in each sound
all8=(set 'A VCF Emphasis=40' set 'A Env 1 > Waves=40'); for n in 24 2b 30 34 37 3c 40 43; do all8+=(midi 90 $n 64); done
host $all8 run 1 state
host set Sound=1 $all8 run 1
# the digits set what the cursor is on: KEYB. and the arrows move it, and a number of two digits builds up
expect 'KEYB = 3.0000' open click 1159 238 click 1007 253 get KEYB
expect 'Wavetable = 12.0000' open click 1007 293 click 943 253 click 975 253 get Wavetable
expect 'A KL = 7.0000' open click 1115 180 click 1007 293 click 1007 293 click 1007 293 click 1007 293 click 1007 293 click 943 173 get 'A KL'
# a program's number has two digits and loads it; the cursor is there from the start
expect 'KEYB = 2.0000' open click 975 293 click 975 253 run .2 get KEYB
# GROUP turns the knobs to the other group, and DATAT. copies
expect 'B VCF Cutoff = [2-5]?.0000' open click 1072 238 run .1 drag 520 121 40 get 'B VCF Cutoff'
expect 'A VCF Cutoff = 63.0000' open click 1072 238 run .1 drag 520 121 40 get 'A VCF Cutoff'
expect 'B VCF Cutoff = 20.0000' open set 'A VCF Cutoff=20' run .1 click 1115 238 click 943 213 run .1 get 'B VCF Cutoff'
expect 'A LFO Wave = 3.0000' open click 200 121 get 'A LFO Wave'
expect 'Run = 1.0000' open click 1246 238 get Run
# the arpeggio keeps the order in which the keys were pressed; the triangle is the wave whose pitch is easy to measure
local C='13[01]-13[01] ' E='16[45]-16[45] ' G='19[56]-19[56] '
steps "$C$G$E$C" 4 set SEQM=1 set Run=1 set Clock=5 set 'A Release 2=14' set 'A Waves Osc=60' midi 90 30 64 midi 90 37 64 midi 90 34 64
bent '2[12][90]-220 24[67]-24[67] 2[12][90]-220 ' set 'A Waves Osc=60' run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
host open hold 300 480 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey knob waits until it reaches the cutoff
expect 'A VCF Cutoff = [45]?.0000' open midi BF 15 7F run .1 midi BF 15 60 run .1 click 700 40 click 700 40 get 'A VCF Cutoff'
# the drawer makes the window taller, and its boxes work
expect 'SEMIT 2 = [1-9]*' open click 1202 238 run .1 drag 789 642 -40 get 'SEMIT 2'
host open ctl '{"cmd":"patch","name":"long dawn"}' midi 90 30 64 midi 90 37 64 midi 90 40 64 run 2 shot target/check/tablep82_folded.png click 1202 238 run .5 shot target/check/tablep82.png
}
frankensynth26() {
use Frankensynth-26 Fr26
all8=(); for n in 24 2b 30 34 37 3c 40 43; do all8+=(midi 90 $n 64); done
host $all8 run 1 state
# the heaviest parts, with the filter moved by an oscillator, on eight voices
heavy=(set 'Osc 1 Part=5' set 'Osc 2 Part=5' set 'Osc 1 Sub=0.5' set 'Osc 2 Sub=0.5' set 'Osc 2 Level=0.8' set 'Ring Mod Level=0.5' set 'Noise Level=0.3' set 'High-pass Part=3'
  set 'Filter Part=3' set 'Amp Part=1' set 'Chorus Part=2' set 'Matrix 2 Source=9' set 'Matrix 2 Destination=5' set 'Matrix 2 Amount=0.3')
host $heavy $all8 run 1 state
# the same with Digi-Y83's operators, the heaviest oscillator, one moving the other's index, and Twin-Y77's ring modulator
host $heavy set 'Ring Modulator Part=1' set 'Osc 1 Part=6' set 'Osc 2 Part=6' set 'Osc 1 Feedback=1' set 'Osc 2 Feedback=1' set 'Matrix 3 Source=10' set 'Matrix 3 Destination=14' set 'Matrix 3 Amount=0.3' $all8 run 1 state
# and with two wavetables, which run at a clock of their own
host $heavy set 'Osc 1 Part=8' set 'Osc 2 Part=8' set 'Osc 1 Wave=15' set 'Osc 2 Wave=12' $all8 run 1 state
# a part's plate steps to the next one; its module changes with it, and so do the controls that are there to move
expect 'Filter Part = 1.0000' open click 315 287 get 'Filter Part'
expect 'Cutoff = 0.9*' open click 315 287 run .1 drag 178 344 -20 get Cutoff
expect 'High-pass Position = 1.0000' open click 90 287 run .1 drag 76 344 -20 get 'High-pass Position'
expect 'High-pass Position = 0.0000' open drag 76 344 -20 get 'High-pass Position'
expect 'Env 1 Part = 2.0000' open click 592 287 click 592 287 get 'Env 1 Part'
expect 'Mode = 2.0000' open click 1098 557 get Mode
expect 'Matrix 2 Source = 2.0000' open drag 511 548 -30 get 'Matrix 2 Source'
expect 'Matrix 1 Amount = 0.7*' open drag 667 510 -40 get 'Matrix 1 Amount'
# the operators have controls of their own
expect 'Osc 1 Ratio = 2.0000' open set 'Osc 1 Part=6' run .1 click 196 123 get 'Osc 1 Ratio'
expect 'Osc 1 Index = 0.8*' open set 'Osc 1 Part=6' run .1 drag 291 144 -10 get 'Osc 1 Index'
# String-A74's oscillator, eight voices on one clock, and its own waves
host set 'Osc 1 Part=7' set 'Osc 2 Part=7' set 'Osc 2 Level=0.8' set 'Osc 1 Sub=0.5' $all8 run 1 state
expect 'Osc 1 Wave = 11.0000' open set 'Osc 1 Part=7' run .1 click 52 156 get 'Osc 1 Wave'
# Twin-Y77's filter has a second cutoff, and which the others don't show
expect 'Filter HP Cutoff = 0.6*' open set 'Filter Part=8' run .1 drag 169 344 -20 get 'Filter HP Cutoff'
expect 'Filter HP Cutoff = 0.3071' open drag 169 344 -20 get 'Filter HP Cutoff'
# Twin-Y77's ring modulator in its slot; a drag in the empty one does nothing
expect 'Ring Modulator Part = 1.0000' open click 1055 287 get 'Ring Modulator Part'
expect 'Ring Modulator Mix = 0.8*' open set 'Ring Modulator Part=1' run .1 drag 959 344 -20 get 'Ring Modulator Mix'
expect 'Ring Modulator Mix = 0.5000' open drag 959 344 -20 get 'Ring Modulator Mix'
# every part of the filter slot is chosen while a chord sounds, and it goes on sounding
host open midi 90 30 64 midi 90 37 64 run .3 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 > target/check/frankensynth26_swap.txt
[[ $(grep -c 'peak 0.[0-9]*[1-9]' target/check/frankensynth26_swap.txt) == 10 ]] && echo "ok   parts change under a chord" || { echo "FAIL a part is silent"; exit 1; }
bent '220-220 24[67]-24[67] 220-220 ' set Drift=0 run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
host open hold 300 736 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey knob waits until it reaches the cutoff
expect 'Cutoff = 0.7*' open midi BF 15 10 run .1 midi BF 15 60 run .1 click 700 20 click 700 20 get Cutoff
# a patch, as in the manual's picture
host open ctl '{"cmd":"patch","name":"cheap clock"}' midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1 shot target/check/frankensynth26.png
# a cable from jack to jack, moved to another input, and pulled out again; its plug, and not a control under the cable, is what the mouse gets
wired() { local want="$1"; shift; local got=$(host open "$@" ctl '{"cmd":"cables"}' | sed -n 's/^ctl {"cables":\(\[[^]]*\]\).*/\1/p' | tail -1)
  [[ $got == $want ]] && echo "ok   cables: $got" || { echo "FAIL cables: wanted $want, got $got"; exit 1; }; }
wired '["osc1 > fm2"]' pull 343 237 333 0
wired '["osc1 > pw2"]' pull 343 237 333 0 pull 676 237 76 0
wired '[]' pull 343 237 333 0 pull 676 237 0 60
wired '["lfo > cut_env"]' ctl '{"cmd":"cables","plug":["lfo > cut_env"]}' click 700 25 click 700 25
# cables from every part to every other, eight voices with both heaviest oscillators; then the same patch without them
dense='["osc2 > key1","noise > fm1","env1 > pw1","lfo > key2","osc1 > fm2","held > pw2","sub1 > sync2","filter > ring_a","osc2 > ring_b","osc1 > in1","osc2 > in2","ring > in_ring","noise > in_noise","mix > hpf_in","hpf > filter_in","env2 > cut_env","osc2 > cut_lfo","key > cut_key","lfo > gate1","filter > vca_in","chorus > vca_add","env1 > vca_cv","osc2 > sh_in","sub2 > sh_trig","ring > row1","osc1 > row2","held > row3","pressure > row4","velocity > row5","wheel > row6","chorus > rm_in","rm > amp_in","amp > chorus_in","voices > out_in"]'
[[ $(host open $heavy ctl "{\"cmd\":\"cables\",\"plug\":$dense}" $all8 run 1 | tee target/check/frankensynth26_dense.txt | grep -c 'peak 0.[0-9]*[1-9]') -ge 1 ]] && grep '^run' target/check/frankensynth26_dense.txt || { echo "FAIL a dense patch is silent"; exit 1; }
host open $heavy $all8 run 1
# plugged and unplugged under a chord
host open midi 90 30 64 midi 90 37 64 run .2 ctl '{"cmd":"cables","plug":["osc1 > cut_lfo"]}' run .2 ctl '{"cmd":"cables","unplug":["cut_lfo"]}' run .2 > target/check/frankensynth26_plug.txt
[[ $(grep -c 'peak 0.[0-9]*[1-9]' target/check/frankensynth26_plug.txt) == 3 ]] && echo "ok   cables under a chord" || { echo "FAIL a cable silences the chord"; exit 1; }
}
stringa74() {
use String-A74 St74
# all 49 keys at once with every register on; the last one still adds its note
all49=(); for ((n = 36; n < 85; n++)); do all49+=(midi 90 $(printf %x $n) 64); done
host set Contrabass=1 set Cello=1 set Trumpet=1 set Horn=1 $all49 run 1 state
last() { host $@ run 1 | sed -n 's/ cpu.*//p'; }
[[ $(last $all49) != $(last ${all49[1,-4]}) ]] && echo "ok   49 keys" || { echo "FAIL the 49th key is silent"; exit 1; }
host open midi 90 30 64 midi 90 37 64 midi 90 40 64 shot target/check/stringa74.png
# buttons, sliders that lie on their sides, and the switch for the output
expect 'Violin = 0.0000' open click 1070 164 get Violin
expect 'Cello = 1.0000' open click 508 164 get Cello
expect 'Modulation = 0.0000' open click 1267 290 get Modulation
expect 'Output = 1.0000' open click 1275 354 get Output
expect 'Crescendo = 0.5*' open pull 672 164 40 0 get Crescendo
expect 'Volume = 0.3[89]*' open pull 939 164 -15 0 get Volume
expect 'Volume = 0.6000' open drag 939 164 -30 get Volume   # up and down does nothing
# only the low end of each range is the note; its overtones cross zero more often
bent '2[12]?-* 24?-* ' set Modulation=0 set Violin=0 run .3 run .5 midi E0 7F 7F run .3 run .5
host open hold 320 370 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey fader waits until it reaches the slider
expect 'Crescendo = 0.0000' open midi BF 06 40 run .1 click 700 40 get Crescendo
expect 'Crescendo = 0.5*' open midi BF 06 00 run .1 midi BF 06 40 run .1 click 700 40 click 700 40 get Crescendo
}
wireom75() {
use Wire-Om75 Wi75
# the heaviest: eight players, every tone and every speaker
host set Tutti=1 set Springs=1 set Gong=1 set Palme=1 set Valves=0.5 set Players=7 midi 90 3C 64 run 1 state
host open midi 90 45 64 run .3 shot target/check/wireom75.png
expect 'Creux = 1.0000' open click 91 95 get Creux
expect 'Springs = 1.0000' open click 575 320 get Springs
expect 'Keys Play = 1.0000' open click 90 304 get 'Keys Play'
expect 'Ring Volume = 1.0000' open click 214 550 get 'Ring Volume'
expect 'Breath = 0.3*' open drag 210 154 -60 get Breath
expect 'Intensity = 0.[2-6]*' open drag 76 560 -60 get Intensity
# the ring: where the mouse is gives the pitch, and how high it is the volume; it stays where it was let go, and is silent
near() { awk -v x="$2" -v lo="$3" -v hi="$4" 'BEGIN { exit !(x >= lo && x <= hi) }' && echo "ok   $1: $2" || { echo "FAIL $1: $2, not $3 to $4"; exit 1; }; }
heard() { sed -n 's/^run 0.20 s: peak [0-9.]* rms \([0-9.]*\).* pitch \([0-9.]*\) to.*/\'$1'/p' <<< $got; }
got=$(host open hold 843 380 0 0 run .3 run .2 hold 1000 380 0 0 run .3 run .2 hold 1000 455 0 0 run .3 run .2 drop run .5 run .2)
hz=($(heard 2)) rms=($(heard 1))
near 'ring in the middle' $hz[1] 253 255.5; near 'ring to the right' $hz[2] 480 500; near 'a finger low on the strip' $rms[3] 0.00001 $((rms[2] / 10)); near 'let go' $rms[4] 0 0.0001
# a trackpad's pressure in place of the height, while the host has such events; without them the height goes on giving the volume
got=$(host open set 'Ring Volume=1' hold 843 380 0 0 run .3 run .2 force 1 .5 run .3 run .2 force 2 1 run .3 run .2 force 0 0 run .3 run .2 drop)
rms=($(heard 1))
near 'no pressure known: the height' $rms[1] 0.02 1; near 'pressed deeply' $rms[3] $((rms[2] * 4)) 1; near 'not pressed' $rms[4] 0 0.0001
# HAND: a key is silent until the wheel, breath, pressure or a pedal gives it a volume
got=$(host set Mode=1 midi 90 45 64 run .2 midi B0 01 7F run .3 run .2 midi B0 01 00 run .3 run .2 midi B0 02 7F run .3 run .2 midi B0 02 00 midi D0 7F 00 run .3 run .2)
rms=($(heard 1))
near 'a key alone' $rms[1] 0 0; near 'wheel' $rms[2] 0.02 1; near 'wheel down' $rms[3] 0 0.0001; near 'breath' $rms[4] 0.02 1; near 'pressure' $rms[5] 0.02 1
bent '220-220 23[23]-23[34] 220-220 ' run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
expect 'Intensity = 0.0000' open midi BF 05 40 run .1 click 700 20 get Intensity
}
effects() {
use Poly-S78 Po78
# the effects: off to begin with, and each synth has them; the board opens from its button, and its switches and knobs work
for x in Mono-R82:Mo82 Poly-S78:Po78 Mono-M70:Mo70 Poly-R82:Po82 Duo-A78:Du78 Quad-R78:Qu78 Octa-Ob80:Oc80 Mono-K78:Mo78 Mono-K78:aufx:Mi78@1 Table-P82:Ta82 Twin-Y77:Tw77 Digi-Y83:Dg83 Hybrid-R87:Hy87 Bass-R81:Ba81 Drum-R80:Dr80 Drum-Ob80:Do80 Drum-L82:Dr82 Frankensynth-26:Fr26 String-A74:St74 Wire-Om75:Wi75 Talk-E77:aumf:Tk77 Talk-E77:aufx:Ti77@1 Talk-E76:aumf:Tk76 Talk-E76:aufx:Ti76@1; do
  use ${x%%:*} ${x#*:}
  [[ $(host info | grep -cE '^  FX (EQ|Compressor|Drive|Phase|Pitch|Chorus|Echo|Reverb) +0\.\.1 now 0$|^  FX Echo Note +0\.\.14 now 0$') -eq 9 ]] && echo "ok   effects are there and off" || { echo "FAIL effects of $x"; exit 1; }
  host set 'FX EQ=1' set 'FX EQ Bass=0.3' set 'FX Drive=1' set 'FX Drive Drive=0.8' set 'FX Chorus=1' set 'FX Chorus Rate=0.7' set 'FX Echo=1' set 'FX Echo Time=0.6' set 'FX Reverb=1' set 'FX Reverb Mix=0.4' \
    set 'FX Compressor=1' set 'FX Compressor Ratio=0.9' set 'FX Echo Note=5' set 'FX Pitch=1' set 'FX Pitch Left=0.6' run .1 state
done
use Mono-R82 Mo82; expect 'FX Reverb = 1.0000' open click 794 255 click 1092 180 get 'FX Reverb'
use Mono-M70 Mo70; expect 'FX Reverb = 1.0000' open click 876 20 click 1180 207 get 'FX Reverb'
use Poly-R82 Po82; expect 'FX Reverb = 1.0000' open click 1199 271 click 1000 159 get 'FX Reverb'
use Duo-A78 Du78;  expect 'FX Reverb = 1.0000' open click 632 522 click 1205 171 get 'FX Reverb'
use Quad-R78 Qu78; expect 'FX Reverb = 1.0000' open click 1253 581 click 1216 159 get 'FX Reverb'
use Octa-Ob80 Oc80; expect 'FX Reverb = 1.0000' open click 1255 312 click 1227 157 get 'FX Reverb'
use Mono-K78 Mo78; expect 'FX Reverb = 1.0000' open click 1262 543 click 1232 187 get 'FX Reverb'
use Table-P82 Ta82; expect 'FX Reverb = 1.0000' open click 1380 24 click 1317 201 get 'FX Reverb'
use Twin-Y77 Tw77; expect 'FX Reverb = 1.0000' open click 1349 23 click 1316 197 get 'FX Reverb'
use Digi-Y83 Dg83; expect 'FX Reverb = 1.0000' open click 1288 219 click 1236 155 get 'FX Reverb'
use Drum-K79 Dr79; expect 'FX Reverb = 1.0000' open click 735 31 click 1106 211 get 'FX Reverb'
use Drum-R80 Dr80; expect 'FX Reverb = 1.0000' open click 635 31 click 1106 211 get 'FX Reverb'
use Drum-Ob80 Do80; expect 'FX Reverb = 1.0000' open click 895 52 click 1110 348 get 'FX Reverb'
use Drum-L82 Dr82; expect 'FX Reverb = 1.0000' open click 895 52 click 1110 300 get 'FX Reverb'
use Hybrid-R87 Hy87; expect 'FX Reverb = 1.0000' open click 1288 45 click 1239 206 get 'FX Reverb'
use Bass-R81 Ba81; expect 'FX Reverb = 1.0000' open click 971 92 click 1098 271 get 'FX Reverb'
use Frankensynth-26 Fr26; expect 'FX Reverb = 1.0000' open click 962 26 click 1316 200 get 'FX Reverb'
use String-A74 St74; expect 'FX Reverb = 1.0000' open click 174 356 click 1213 157 get 'FX Reverb'
use Wire-Om75 Wi75; expect 'FX Reverb = 1.0000' open click 1265 22 click 1267 198 get 'FX Reverb'
use Talk-E77 aumf:Tk77; expect 'FX Reverb = 1.0000' open click 406 215 click 1208 411 get 'FX Reverb'
use Talk-E76 aumf:Tk76; expect 'FX Reverb = 1.0000' open click 335 78 click 1320 247 get 'FX Reverb'
use Poly-S78 Po78
expect 'FX Chorus = 1.0000'  open click 878 27 click 939 210 get 'FX Chorus'
expect 'FX Pitch = 1.0000'   open click 878 27 click 770 210 get 'FX Pitch'
expect 'FX Chorus Mix = 0.6*' open click 878 27 drag 980 97 -20 get 'FX Chorus Mix'
# what the board covers can't be moved through it, what it leaves free can; closed, its place is the panel's again
expect 'Resonance = 0.1000'  open click 878 27 drag 864 130 -40 get Resonance
expect 'Vintage = 0.4*'      open click 878 27 drag 650 380 -30 get Vintage
expect 'FX Chorus = 0.0000'  open click 878 27 click 878 27 click 939 210 get 'FX Chorus'
# a script gives a ratio as it is written on the unit
expect 'FX Compressor Ratio = 0.7500' open ctl '{"cmd":"set","values":{"fx_comp_ratio":4}}' click 1100 460 get 'FX Compressor Ratio'
expect 'FX Compressor Ratio = 0.0000' open ctl '{"cmd":"set","values":{"fx_comp_ratio":1}}' click 1100 460 get 'FX Compressor Ratio'
# the echo's note: its arrows step through the notes and stop at the ends, and the box between them does nothing
expect 'FX Echo Note = 2.0000' open click 878 27 click 1117 213 click 1117 213 get 'FX Echo Note'
expect 'FX Echo Note = 1.0000' open click 878 27 click 1117 213 click 1117 213 click 1072 213 get 'FX Echo Note'
expect 'FX Echo Note = 0.0000' open click 878 27 click 1072 213 click 1094 213 get 'FX Echo Note'
expect 'FX Echo Note = 14.0000' open set 'FX Echo Note=14' click 878 27 click 1117 213 get 'FX Echo Note'
# a hardware knob can be bound to a pedal's
expect 'FX Chorus Mix = 0.75*' open click 878 27 rclick 980 97 midi B0 4A 0E run .1 midi B0 4A 60 run .1 click 1100 460 click 1100 460 get 'FX Chorus Mix'
# a patch brings its effects, and one without them turns them off
expect 'FX Chorus Mix = 0.4000' open ctl '{"cmd":"patch","name":"rule the world chords"}' click 1100 460 get 'FX Chorus Mix'
expect 'FX Chorus = 0.0000' open ctl '{"cmd":"patch","name":"rule the world chords"}' click 1100 460 ctl '{"cmd":"patch","name":"warm pad"}' click 1100 460 get 'FX Chorus'
# the tail of a note rings on for the reverb's time and then there is nothing
ring() { host $@ midi 90 3C 64 run .5 midi 80 3C 0 run 1 run .2 run 8 run .2 | sed -n 's/^run.*peak \([^ ]*\).*/\1/p'; }
dry=($(ring)) got=($(ring set 'FX Reverb=1' set 'FX Reverb Decay=0.45'))
(( got[3] > 0.001 && dry[3] < 0.0001 && got[5] == 0 )) && echo "ok   reverb tail: $got, without: $dry" || { echo "FAIL reverb tail: $got, without: $dry"; exit 1; }
# a click's echo comes back a quarter note later: at the host's tempo, at the last one it gave if it gives none, also while the song is stopped,
# and at 120 if it never gave one. A whole note at 40 would last 6 s and is halved. In each case the run after the echo is due is the one that sounds
echoes() { local name="$1" due="$2"; shift 2
  local got=($(host set 'FX Echo=1' set 'FX Echo Note=9' set 'FX Echo Mix=1' set 'FX Echo Repeats=0' "$@" run .1 midi 90 3C 64 run .05 midi 80 3C 0 run $(( due - .1 )) run .15 | sed -n 's/^run.*peak \([^ ]*\).*/\1/p'))
  (( got[-2] < 0.001 && got[-1] > 0.01 )) && echo "ok   echo after $due s: $name" || { echo "FAIL echo after $due s, $name: $got"; exit 1; }; }
echoes 'tempo 60' 1 tempo 60 play 0
echoes 'the song stopped' 1 tempo 60 stop
echoes 'no tempo any more' 1 tempo 60 run .1 tempo 0 stop
echoes 'never a tempo' .5 tempo 0
echoes 'a whole note at 40' 3 tempo 40 set 'FX Echo Note=14'
use Bass-R81 Ba81
expect 'FX Echo Note = 8.0000' open ctl '{"cmd":"patch","name":"rain gauge"}' click 1100 580 get 'FX Echo Note'
# a project from before the compressor and the echo's notes has them off
use Octa-Ob80 Oc80
expect 'FX Compressor = 0.0000' load plugins/octaob80/before-halves.aupreset get 'FX Compressor'
expect 'FX Echo Note = 0.0000' load plugins/octaob80/before-halves.aupreset get 'FX Echo Note'
use Poly-S78 Po78
host open ctl '{"cmd":"patch","name":"rule the world pulse"}' click 878 27 shot target/check/effects.png
}
# every plug-in as CLAP and VST3 too: listed as what it is, and playing the same samples in both
formats() {
echo "-- CLAP and VST3"
source scripts/bundles.sh
for p in $P; do named $p; turn target/formats target/bundle/$NAME.component/Contents/MacOS/$NAME 2>/dev/null | grep -v '^id' || { echo "FAIL $p as CLAP or VST3"; exit 1; }; done
}
# Logic knows a parameter by its place in the Audio Unit's list: the last release's are where they were
order() {
source scripts/bundles.sh
local p u i t s
for p in $P; do
  named $p; i=0
  while u=$(plutil -extract AudioComponents.$i json -o - target/bundle/$NAME.component/Contents/Info.plist 2>/dev/null); do
    t=$(plutil -extract type raw - <<< $u) s=$(plutil -extract subtype raw - <<< $u)
    echo "$NAME order $s $(turn target/auhost target/bundle/$NAME.component/Contents/MacOS/$NAME ${${(M)t:#aumu}:+$s}${${t:#aumu}:+$t:$s@$i} ids 2>/dev/null | tail -1)"; i=$(( i + 1 ))
  done
done > target/check/order-now.txt
scripts/release/ids.py target/check/order-now.txt --order ${${part:#0}:+--some}
}
# what the others can't see, with one plug-in to a process
panels() {
echo "-- all in one host"
source scripts/bundles.sh
local p b=(); for p in $P; do named $p; b+=target/bundle/$NAME.component; done
turn $one scripts/own_names.py check $b; turn target/panels $b 2>/dev/null | grep -v clap-wrapper
}
closing() {
use Mono-R82 Mo82
# Freed memory is overwritten, so that using it shows. The graphics driver takes and returns some 95 MB when it likes; panels that stayed would take over 400.
local got; got=$(MallocScribble=1 host reopen 24 600 255 | tail -1) || got="the host ended: $got"
[[ $got =~ '^reopen: 0 views and 0 contexts left, (-?[0-9.]+) MB more, (-?[0-9.]+) of it on the heap$' ]] && (( match[1] < 200 && match[2] < 3 )) && echo "ok   closed panels leave memory: $got" || { echo "FAIL closed panels stay in memory: $got"; exit 1; }
}
app() {
echo "-- the app"
for p in $P; do grep -qE 'KIND=(effect|vocoder)' plugins/$p/bundle.env || grep -qE "^    $p [A-Za-z]+,$" app/src/synths.rs || { echo "FAIL $p is not in app/src/synths.rs"; exit 1; }; done
# with no sound device, every synth's panel in turn; then one is set and played from outside, and is as it was left the next time
APP="target/Vintage Synths.app/Contents/MacOS/Vintage Synths"; D=target/check/app; rm -rf $D
local tour=$("$APP" --silent --data $D --tour --for 6)
[[ $tour =~ 'bar drawn over ([0-9]+) of ([0-9]+) synths'$'\n''peak' && $match[1] == $match[2] ]] && echo "ok   every panel, and the bar over it" || { echo "FAIL the tour: $tour"; exit 1; }
# it runs until this end of the pipe is closed
rm -f $D.pipe; mkfifo $D.pipe
"$APP" --silent --data $D --synth polys78 --piped < $D.pipe > target/check/app-run.txt & local pid=$!; exec 8> $D.pipe
answers
$s set cutoff=0.25; $s play "60+64:.5"; exec 8>&-; wait $pid
[[ $(<target/check/app-run.txt) == 'peak 0.'[1-9]* ]] && echo "ok   scripts/synth: $(<target/check/app-run.txt)" || { echo "FAIL the app played nothing"; exit 1; }
"$APP" --silent --data $D --piped < $D.pipe > /dev/null & pid=$!; exec 8> $D.pipe
answers
[[ $($s get cutoff) == 'cutoff '*' 0.25 '* && $(scripts/synth list) == *"Poly-S78, process $pid"* ]] && echo "ok   settings are kept" || { echo "FAIL settings are lost"; exit 1; }
exec 8>&-; wait $pid
}
# an effect's last run, by what it printed
through() { local want="$1"; shift; local got=$(host "$@" | grep '^run' | tail -1); [[ $got == ${~want} ]] && echo "ok   $SUB:${got#run}" || { echo "FAIL wanted $want, got $got"; exit 1; }; }
chorusr82() {
use Chorus-R82 aufx:Ch82
# what goes in comes out unchanged when it is off, also after it was on; on, a sine becomes wide without getting louder
for SUB in aufx:Ch82 aufx1:Ch82 aufx11:Ch82; do
  through '*changed 0.0000000' tone 440 .3 run .5 set Chorus=0 run .5 run .5
  through '*changed 0.[1-9]*' tone 440 .3 run .5 run 1
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run .5 run .5
done
SUB=aufx1:Ch82; through '*L-R 0.[1-9]*' tone 440 .3 run .5 run 1
SUB=aufx11:Ch82; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Ch82
host tone 440 .3 run .1 info | grep -qx 'tail 0.060 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Chorus=3 set Mix=0.3 tone 440 .3 run .1 state
# the buttons: I is on; II joins it; I goes; OFF; between their row and the title there is nothing to push
expect 'Chorus = 3.0000' open click 183 148 get Chorus
expect 'Chorus = 2.0000' open click 183 148 click 131 148 get Chorus
expect 'Chorus = 0.0000' open click 79 148 get Chorus
expect 'Chorus = 1.0000' open click 183 80 get Chorus
expect 'Mix = 0.7*' open drag 315 123 -36 get Mix
expect 'Mix = 0.5652' open drag 315 123 -36 twice 315 123 get Mix
# nothing here can be bound, played or opened: right-clicks and clicks beside the controls do nothing
expect 'Mix = 0.5652' open rclick 315 123 click 200 24 click 390 100 get Mix
host open tone 440 .3 shot target/check/chorusr82.png
}
ensemblea74() {
use Ensemble-A74 aufx:En74
SUB=aufx:En74; host tone 440 .3 run .5 run 1
for SUB in aufx:En74 aufx1:En74; do
  got=$(host tone 440 .3 run .5 set Modulation=0 run .5 run .5 | grep '^run' | tail -1); [[ $got == *'changed 0.0000000' ]] && echo "ok   $SUB off" || { echo "FAIL $got"; exit 1; }
  got=$(host tone 440 .3 run .5 run 1 | grep '^run' | tail -1); [[ $got == *'L-R 0.'*[1-9]* ]] && echo "ok   $SUB wide" || { echo "FAIL $got"; exit 1; }
done
SUB=aufx:En74
expect 'Modulation = 0.0000' open click 101 148 get Modulation
host open tone 440 .3 shot target/check/ensemblea74.png
}
phasecm74() {
use Phase-Cm74 aufx:Ph74
# direct is the sound unchanged, also after it was mixed; both and delayed change it, and it ends after its input
for SUB in aufx:Ph74 aufx1:Ph74 aufx11:Ph74; do
  through '*changed 0.0000000' tone 440 .3 run .5 set Output=0 run .5 run .5
  through '*changed 0.[1-9]*' tone 440 .3 run .5 run 1
  through '*peak 0.0000 *' set Fault=1 tone 440 .3 run .5 tone 0 0 run 1.5 run .5
done
SUB=aufx:Ph74
host tone 440 .3 run .1 info | grep -qx 'tail 1.900 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Output=2 set Fault=0.3 set 'Delay Bias=0.2' tone 440 .3 run .1 state
expect 'Output = 0.0000' open click 190 258 get Output
expect 'Output = 2.0000' open click 285 258 get Output
expect 'Delay Bias = 0.6*' open drag 515 142 -40 get 'Delay Bias'
expect 'Control Sensitivity = 0.1*' open drag 285 70 36 get 'Control Sensitivity'
expect 'Fault = 0.5*' open drag 371 252 -90 get Fault
expect 'Fault = 0.0000' open drag 371 252 -90 twice 371 252 get Fault
host open tone 440 .3 shot target/check/phasecm74.png
}
phasese68() {
use Phase-Se68 aufx:Ps68
# it pulses, also with one side as on the original; a tone in the middle stays there; and it ends after its input
for SUB in aufx:Ps68 aufx1:Ps68 aufx11:Ps68; do
  through '*changed 0.[1-9]*' tone 440 .3 run .5 run 1
  through '*peak 0.0000 *' set Intensity=1 set Speed=1 tone 440 .3 run .5 tone 0 0 run 1.2 run .5
done
SUB=aufx11:Ps68; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Ps68
host tone 440 .3 run .1 info | grep -qx 'tail 6.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Speed=.5 set Intensity=.4 set Mode=1 set Cancel=1 tone 440 .3 run .1 state
expect 'Mode = 1.0000' open click 218 146 get Mode
expect 'Mode = 0.0000' open click 218 146 click 198 146 get Mode
expect 'Cancel = 1.0000' open click 704 369 get Cancel
expect 'Volume = 0.[89]*' open drag 88 146 -30 get Volume
expect 'Intensity = 0.[89]*' open drag 344 146 -30 get Intensity
expect 'Intensity = 0.7000' open drag 344 146 -30 twice 344 146 get Intensity
expect 'Speed = 0.[6-9]*' open drag 664 196 -60 get Speed
host open tone 440 .3 shot target/check/phasese68.png
}
drivepc79() {
use Drive-Pc79 aufx:Dp79
# more distortion is louder and then stays; the filter takes the edge off; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Dp79 aufx1:Dp79 aufx11:Dp79; do
  through '*peak 0.02* *' tone 440 .1 set Distortion=0 run .5 run .5
  through '*peak 0.19* *' tone 440 .1 set Distortion=1 run .5 run .5
  through '*peak 0.16* *' tone 440 .1 set Distortion=1 set Filter=1 run .5 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' set Distortion=1 tone 440 .3 run .5 tone 0 0 run 2.5 run .5
done
SUB=aufx11:Dp79; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Dp79
host tone 440 .3 run .1 info | grep -qx 'tail 3.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Distortion=.7 set Filter=.3 set Volume=.4 set On=0 tone 440 .3 run .1 state
expect 'Distortion = 0.[6-9]*' open drag 168 100 -30 get Distortion
expect 'Distortion = 0.5000' open drag 168 100 -30 twice 168 100 get Distortion
expect 'Filter = 0.[1-4]*' open drag 280 100 30 get Filter
expect 'Volume = 0.[89]*' open drag 392 100 -30 get Volume
expect 'On = 0.0000' open click 280 402 get On
host open tone 440 .3 shot target/check/drivepc79.png
}
wahdu82() {
use Wah-Du82 aufx:Wd82
# the pedal decides how loud a tone is; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Wd82 aufx1:Wd82 aufx11:Wd82; do
  through '*peak 0.4[67]* *' tone 440 .1 set Pedal=0 run .5 run .5
  through '*peak 0.08* *' tone 440 .1 set Pedal=1 run .5 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run .5 run .5
done
# a foot pedal over MIDI, as controller 11 or 4, on any channel; heard with the window closed too, and kept by a project; the host's own moves win if they come later
through '*peak 0.4[67]* *' tone 440 .1 run .5 midi B0 0B 00 run .5 run .5
through '*peak 0.08* *' tone 440 .1 run .5 midi B3 04 7F run .5 run .5
through '*peak 0.11* *' tone 440 .1 run .5 midi B0 01 7F run .5 run .5   # the modulation wheel is a synth's
SUB=aufx:Wd82
host tone 440 .3 run .1 info | grep -qx 'tail 2.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Pedal=.7 set Level=.3 set On=0 tone 440 .3 run .1 state
expect 'Pedal = 0.5039' open midi B0 0B 40 run .1 click 30 450 click 30 450 get Pedal
expect 'Pedal = 0.3000' open midi B0 0B 40 run .1 click 30 450 click 30 450 set Pedal=.3 run .1 click 30 450 get Pedal
host run .1 midi B0 0B 60 run .1 save target/check/wahdu82.aupreset > /dev/null
expect 'Pedal = 0.7559' load target/check/wahdu82.aupreset get Pedal
expect 'Pedal = 0.[78]*' open drag 290 235 -80 get Pedal
expect 'Pedal = 0.5000' open drag 290 235 -80 twice 290 235 get Pedal
expect 'On = 0.0000' open click 490 100 get On
expect 'Level = 0.[6-7]*' open drag 90 364 30 get Level
host open tone 440 .3 shot target/check/wahdu82.png
}
tape70() {
use Tape-70 aufx:Ta70
# stopped, the sound goes through unchanged and there is no tail; the host counts the keys as STOP 0, PLAY 1, RECORD 2, SONG 3
for SUB in aufx:Ta70 aufx1:Ta70 aufx11:Ta70; do through '*changed 0.0000000' tone 440 .3 run .5; done
SUB=aufx:Ta70
tail_is() { local want="$1"; shift; local got=$(host "$@" run .1 info | grep '^tail'); [[ $got == "tail "${~want}" s" ]] && echo "ok   $got" || { echo "FAIL wanted a tail of $want, got $got"; exit 1; }; }
tail_is 0.000 tone 440 .3
tail_is '<1000->.*' tone 440 .3 set Key=3          # nothing may stop it from waiting for its bar
# record, then play at half the speed with the input off; the end of the phrase is the end
hand=(set Wow=0 set Motor=0 set Input=0 tone 440 .3 set Key=2 run 2 tone 0 0)
through '*pitch 2[12]?.? to 22?.? Hz*' $hand set Speed=0.25 set Key=1 run .2 run 2
through '*peak 0.0000 *' $hand set Key=1 run 2.2 run .5
through '*peak 0.0000 *' $hand set Key=1 run .5 set Key=0 set 'Echo Mix=0' run .2 run .5
# (375 Hz is 128 samples, so each pass gets the same input) run by the song: bars 1 and 2 are recorded, and heard from bar 3; the host's scale starts at 0. The same again, and from the middle of what is played
bars=(set Input=0 set Reverse=1 set Key=3 set Bars=1 set 'Play From Bar=2' tempo 120)
pass() { host $bars "$@" | grep '^run' | tail -1 | sed 's/ cpu.*//'; }
one=$(pass tone 375 .3 play 0 run 4 tone 0 0 run 1 run 1)
[[ $one == *'peak 0.'[1-9]* && $one == $(pass tone 375 .3 play 0 run 4 tone 0 0 run 1 run 1) ]] && echo "ok   song:$one" || { echo "FAIL song:$one"; exit 1; }
again=$(pass tone 375 .3 play 0 run 4 tone 0 0 run 3 play 0 tone 375 .3 run 4 tone 0 0 run 1 run 1)
[[ $again == $one ]] && echo "ok   again:$again" || { echo "FAIL again:$again"; exit 1; }
middle=$(pass tone 375 .3 play 0 run 4 play 9 tone 0 0 run .5 run 1)
[[ $middle == $one ]] && echo "ok   middle:$middle" || { echo "FAIL middle:$middle"; exit 1; }
host set Key=2 set Speed=0.7 set 'Echo Mix=0.4' set 'Record From Bar=500' tone 440 .3 run .1 state
# the keys, where pushing the lit one stops; the buttons; the steppers' arrows and a drag; the knobs
expect 'Key = 2.0000' open click 171 420 get Key
expect 'Key = 1.0000' open click 171 420 run .1 click 265 420 get Key
expect 'Key = 0.0000' open click 265 420 click 265 420 get Key
expect 'Key = 3.0000' open click 359 420 get Key
expect 'Reverse = 1.0000' open click 456 420 get Reverse
expect 'Loop = 0.0000' open click 534 420 click 534 420 get Loop
expect 'Bars = 4.0000' open click 764 394 get Bars
expect 'Play From Bar = 3.0000' open click 886 446 get 'Play From Bar'
expect 'Record From Bar = 20.0000' open drag 664 420 -30 get 'Record From Bar'
expect 'Speed = 0.7*' open drag 74 515 -40 get Speed
expect 'Echo Mix = 0.5*' open drag 866 515 -100 get 'Echo Mix'
host open tone 440 .3 set Key=2 run 6 set Reverse=1 set Key=1 run 1.5 shot target/check/tape70.png
}
pitchev75() {
use Pitch-Ev75 aufx:Pi75
# LINE out, the sound goes through unchanged and has no tail; in, it is wide, also from mono, and ends after its input
for SUB in aufx:Pi75 aufx1:Pi75 aufx11:Pi75; do
  through '*changed 0.0000000' tone 440 .3 run .5 set Line=0 run .5 run .5
  through '*changed 0.[1-9]*' tone 440 .3 run .5 run 1
  through '*peak 0.0000 *' set 'Left Feedback=0.7' tone 440 .3 run .5 tone 0 0 run 5 run .5
done
for SUB in aufx:Pi75 aufx1:Pi75; do through '*L-R 0.*[1-9]*' tone 440 .3 run .5 run 1; done
SUB=aufx:Pi75
tail_is() { local want="$1"; shift; local got=$(host "$@" run .1 info | grep '^tail'); [[ $got == "tail "${~want}" s" ]] && echo "ok   $got" || { echo "FAIL wanted a tail of $want, got $got"; exit 1; }; }
tail_is 0.000 set Line=0
tail_is '<1000->.*' set 'Left Feedback=1'
# an octave up and down in both sounds, and linked the right does as the left
only=(set Dry=0 set 'Right Pitch Select=0' tone 400 .3)
for n in 0 1; do
  # (at 1975's splice an octave down is so quiet for a moment that the host counts the converter's steps as pitch)
  high=('*' '20?.? Hz*')
  through '*L-R 0.0000 *pitch (7[89]|80)?.? to 80?.? Hz*' $only set Sound=$n set Link=1 set 'Left Pitch Select=8' run .5 run .3
  through '*L-R 0.0000 *pitch (19|20)?.? to '"${high[n+1]}" $only set Sound=$n set Link=1 set 'Left Pitch Select=2' run .5 run .3
done
# far past 100 % it stays within what the converter lets through
through '*peak [1-3].*' set 'Left Feedback=1' set 'Right Feedback=1' set 'Left Input Level=1' tone 440 .9 run 3 tone 0 0 run 3 run 1
host set 'Left Feedback=0.76' set 'Right Added Delay=9' set 'Left Pitch Select=4' tone 440 .3 run .1 state
# the delays add up and 0 clears them; the pitches, where pushing the lit one goes back to MAN; the switches; the knobs
expect 'Left Added Delay = 10.0000' open click 160 150 click 244 150 get 'Left Added Delay'
expect 'Right Added Delay = 0.0000' open click 160 330 click 76 330 get 'Right Added Delay'
expect 'Left Pitch Select = 8.0000' open click 711 150 get 'Left Pitch Select'
expect 'Right Pitch Select = 0.0000' open click 396 330 click 396 330 get 'Right Pitch Select'
expect 'Line = 0.0000' open click 350 406 get Line
expect 'Sound = 1.0000' open click 502 406 get Sound
expect 'Sound = 0.0000' open click 502 406 click 457 406 get Sound
expect 'Link = 1.0000' open click 610 406 get Link
expect 'Left Manual Pitch = 0.6*' open set 'Left Manual Pitch=0.5' drag 520 62 -20 get 'Left Manual Pitch'
expect 'Right Feedback = 0.5*' open drag 208 242 -100 get 'Right Feedback'
expect 'Wet = 0.[0-3]*' open drag 836 408 80 get Wet
host open set 'Left Feedback=0.76' set 'Right Feedback=0.8' set Link=1 tone 440 .3 run 1 shot target/check/pitchev75.png
}
talke77() {
use Talk-E77 aumf:Tk77
voice=(feed demo/talke77-voice.wav); chord=(midi 90 30 64 midi 90 37 64 midi 90 3c 64 midi 90 40 64)
# it speaks when there are both a voice and keys, in stereo and in mono; a voice alone gives its consonants, made of noise
for SUB in aumf:Tk77 aumf1:Tk77 aumf11:Tk77; do
  through '*peak 0.[1-9]*' $voice $chord run 3
  through '*peak 0.0000 *' $voice set 'Noise Gate=1' run 3
  through '*peak 0.0000 *' $chord run .5
  through '*changed 0.000000[0-9]' $voice set 'Output Select=0' run .5 run 1
done
SUB=aumf:Tk77
host info | grep -E '^(latency 0|tail 0)'
host $voice $chord set Wave=1 set 'Pin 3=9' set 'Osc Pitch=0.3' run .5 state
# the second Audio Unit drones on its own, or speaks with the sound at its side; without one it is silent
host $chord set 'Output Select=2' set Wave=1 run 3 wav target/check/talke77_side.wav > /dev/null
for SUB in aufx:Ti77@1 aufx1:Ti77@1 aufx11:Ti77@1; do through '*peak 0.[1-9]*' $voice run 3; done
for SUB in aufx+:Ti77@1 aufx1+:Ti77@1 aufx11+:Ti77@1; do
  through '*peak 0.[1-9]*' $voice side target/check/talke77_side.wav set 'Osc Gate=1' set 'Noise Gate=1' run 2.5
  through '*peak 0.0000 *' $voice set 'Osc Gate=1' set 'Noise Gate=1' run 1
done
SUB=aumf:Tk77
# switches by the side they are clicked on, the rotary switch by its names, knobs; pins go in, come out and are dragged
expect 'Meter = 1.0000' open click 290 156 get Meter
expect 'Noise Gate = 0.0000' open click 575 156 click 505 156 get 'Noise Gate'
expect 'Osc Gate = 1.0000' open click 642 173 get 'Osc Gate'
expect 'Output Select = 0.0000' open click 1185 88 get 'Output Select'
expect 'Output Select = 2.0000' open click 1270 88 get 'Output Select'
expect 'Stuffing Release = 0.0000' open click 1010 114 get 'Stuffing Release'
expect 'Speech Level = 0.8*' open drag 126 88 -20 get 'Speech Level'
expect 'Level 16 = 0.5*' open drag 775 444 20 get 'Level 16'
expect 'Pin 1 = 4.0000' open click 896 334 get 'Pin 1'
expect 'Pin 1 = 0.0000' open click 896 297 get 'Pin 1'
expect 'Pin 1 = 0.0000' open pull 896 297 3 2 get 'Pin 1'   # a hand that shakes doesn't put it back
expect 'Pin 2 = 6.0000' open pull 909 310 0 50 get 'Pin 2'
host open $voice hold 300 640 0 0 run 2 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey fader waits until it reaches the band's level
expect 'Level 1 = 0.7000' open midi BF 05 20 run .1 click 700 20 get 'Level 1'
expect 'Level 1 = 0.7*' open midi BF 05 20 run .1 midi BF 05 60 run .1 click 700 20 click 700 20 get 'Level 1'
host open $voice $chord run 2.55 shot target/check/talke77.png
}
talke76() {
use Talk-E76 aumf:Tk76
voice=(feed demo/talke77-voice.wav); chord=(midi 90 30 64 midi 90 37 64 midi 90 3c 64 midi 90 40 64)
# it speaks when there are both a voice and keys, in stereo and in mono; the mixer can let the voice through alone
for SUB in aumf:Tk76 aumf1:Tk76 aumf11:Tk76; do
  through '*peak 0.[1-9]*' $voice $chord run 3
  through '*peak 0.000[0-9] *' $voice set 'Noise Gate=1' run 3   # with the squelch, 70 dB down
  through '*peak 0.000[0-9] *' $chord set 'Noise Gate=1' run .5
  through '*changed 0.000000[0-9]' $voice set 'Mix Vocoder=0' set 'Mix Speech=0.7' run .5 run 1
done
SUB=aumf:Tk76
host info | grep -E '^(latency 0|tail 0)'
host $voice $chord set 'Osc 1 Wave=1' set 'Pins 3=9' set Shifter=1 set Shift=0.42 run .5 state
# the second Audio Unit drones on its own, or speaks with the sound at its side; without one it is silent
host $chord set 'Mix Vocoder=0' set 'Mix Excitation=0.7' run 3 wav target/check/talke76_side.wav > /dev/null
for SUB in aufx:Ti76@1 aufx1:Ti76@1 aufx11:Ti76@1; do through '*peak 0.[1-9]*' $voice run 3; done
for SUB in aufx+:Ti76@1 aufx1+:Ti76@1 aufx11+:Ti76@1; do
  through '*peak 0.[1-9]*' $voice side target/check/talke76_side.wav set 'Osc 1 Gate=1' set 'Noise Gate=1' run 2.5
  through '*peak 0.000[0-9] *' $voice set 'Osc 1 Gate=1' set 'Noise Gate=1' run 1
done
SUB=aumf:Tk76
# levers by the side they are clicked on, the shifter's place by its letters, knobs; pins go in and come out, several to a column
expect 'Freeze = 0.0000' open click 350 122 get Freeze
expect 'Osc 1 Gate = 1.0000' open click 645 341 get 'Osc 1 Gate'
expect 'Osc 2 Wave = 1.0000' open click 730 370 get 'Osc 2 Wave'
expect 'Noise Gate = 0.0000' open click 1036 374 get 'Noise Gate'
expect 'Shifter = 1.0000' open click 640 508 get Shifter
expect 'Shifter Position = 0.0000' open click 1155 398 get 'Shifter Position'
expect 'Shifter Position = 3.0000' open click 1197 398 get 'Shifter Position'
expect 'Speech Level = 0.8*' open drag 110 62 -20 get 'Speech Level'
expect 'Level 22 = 0.4*' open drag 1366 584 40 get 'Level 22'
expect 'Pins 1 = 5.0000' open click 155 222 get 'Pins 1'
expect 'Pins 1 = 0.0000' open click 155 200 get 'Pins 1'
expect 'Pins 1 = 1.0000' open click 155 222 click 155 222 get 'Pins 1'
expect 'Pins 22 = 2097153.0000' open click 386 200 get 'Pins 22'
host open $voice hold 300 800 0 0 run 2 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
host open $voice $chord run 2.55 shot target/check/talke76.png
}
samplef83() {
use Sample-F83 Sa83
host midi 90 3c 64 run 1 state
expect 'Sound = 1.0000' open click 166 69 get Sound
expect 'Play = 1.0000' open click 946 69 get Play
expect 'Volume = 1.0000' open pull 380 623 200 0 get Volume
# a file that is dropped on the screen is taken, and is in the project without the file; a damaged one is refused
python3 - <<'PY'
import math, struct, wave
with wave.open("target/check/drop.wav", "wb") as w:
    w.setparams((1, 2, 44100, 0, "NONE", ""))
    w.writeframes(b"".join(struct.pack("<h", int(12000 * math.sin(2 * math.pi * 220 * i / 44100))) for i in range(30000)))
open("target/check/bad.wav", "wb").write(open("target/check/drop.wav", "rb").read()[:30])
PY
names() { grep '^ctl' | tail -1; }
got=$(host open onto target/check/drop.wav run .3 save target/check/samplef83.plist ctl '{"cmd":"sounds"}' | names)
[[ $got == *DROP* ]] && echo "ok   a dropped file is taken" || { echo "FAIL a dropped file: $got"; exit 1; }
rm target/check/drop.wav
[[ $(host load target/check/samplef83.plist run .1 ctl '{"cmd":"sounds"}' | names) == $got ]] && echo "ok   it comes back with the project" || { echo "FAIL the project lost a sound"; exit 1; }
[[ $(host load target/check/samplef83.plist run .1 midi 90 39 64 run .5 run .3 | tail -1) == *'pitch 2'[12]* ]] && echo "ok   at its own pitch" || { echo "FAIL a loaded sound is out of tune"; exit 1; }
got=$(host open onto target/check/bad.wav run .3 ctl '{"cmd":"sounds"}' | names)
[[ $got == *'"ok":true'* && $got != *BAD* ]] && echo "ok   a damaged file is refused" || { echo "FAIL a damaged file was taken"; exit 1; }
# patterns: silent until the song plays, with it and with PLAY; kept by the project
tram='{"cmd":"patch","name":"clockwork tram"}'
[[ $(host ctl $tram run 1 run 1 | tail -1) == *'peak 0.0000'* ]] && echo "ok   a pattern waits for the song" || { echo "FAIL a pattern plays by itself"; exit 1; }
for how in "play 0" "set Play=1"; do
  host ctl $tram run .1 ${=how} run 2 | tail -1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   it plays after $how" || { echo "FAIL no pattern after $how"; exit 1; }
done
text() { grep -o '"notes":"[^"]*"' | tail -1; }
was=$(host ctl $tram run .1 save target/check/samplef83_r.plist ctl '{"cmd":"sequence"}' | text)
[[ $was == *'song A'* && $(host load target/check/samplef83_r.plist run .1 ctl '{"cmd":"sequence"}' | text) == $was ]] && echo "ok   patterns are kept" || { echo "FAIL patterns changed: $was"; exit 1; }
[[ $(host ctl $tram run .1 ctl '{"cmd":"patch","name":"held breath"}' play 0 run 1 run 1 | tail -1) == *'peak 0.0000'* ]] && echo "ok   patterns go with their patch" || { echo "FAIL a pattern outlives its patch"; exit 1; }
# a note drawn with the mouse
got=$(host open click 1130 39 click 500 116 ctl '{"cmd":"sequence"}' | text)
[[ $got == '"notes":"1 1 '* ]] && echo "ok   note: $got" || { echo "FAIL a click drew $got"; exit 1; }
for page in 143 284 425 566 707 848 989 1130; do host open ctl $tram click $page 39 play 0 run 1 shot target/check/samplef83_$page.png; done
}
units() { scripts/tests.py $crates; }
reads() { scripts/choose.py --audit && scripts/choose_tests.py 2>&1 | sed 's/^FAILED/FAIL/'; }
site() { site/build.py --check; }
fxmatch() { command -v ngspice > /dev/null && command -v uv > /dev/null || { echo "skip fxmatch: brew install ngspice uv"; return; }; turn $one scripts/fxmatch_tests.py 2>&1 | sed 's/^FAILED/FAIL/'; }
# the articles about the originals: their drawings, numbers, figures, and the solver against ngspice
learn() {
  command -v node > /dev/null || { echo "skip the articles: brew install node"; return; }
  local a c on out; export CHECK=1 NODE_NO_WARNINGS=1
  for a in learn/*/article.html(:h:t); do
    turn node learn/build.mjs $a || { echo "FAIL $a"; exit 1; }
    for c in learn/$a/claims.mjs learn/checks/faults.mjs learn/checks/figures.mjs learn/checks/against_ngspice.mjs; do
      [[ $c != *ngspice* ]] || command -v ngspice > /dev/null || { echo "skip $a against ngspice: brew install ngspice"; continue; }
      on=($a); [[ $c != *claims* ]] || on=()   # with a name it works out only that number
      out=$(turn $half node $c ${on[@]} 2>&1) && echo "ok   $a: ${c:t:r}" || { echo "$out"; echo "FAIL $a: ${c:t:r}"; exit 1; }
    done
  done
}
jobs=(mono mono_midi glow arpeggio poly three polyr82 duoa78 quadr78 octaob80 octar81 monok78 gride71 deske71 twiny77 digiy83 samplef83 hybridr87 bassr81 drumk79 drumr80 drumob80 druml82 tablep82 frankensynth26 stringa74 wireom75 effects chorusr82 ensemblea74 phasecm74 phasese68 drivepc79 wahdu82 tape70 pitchev75 talke77 talke76 formats order panels closing app units reads site fxmatch learn)
(( ! part )) || jobs=($chosen)
turns=target/check/turns; rm -f $turns; mkfifo $turns; exec 6<>$turns; put 6 ${SYNTH_CORES:-16}
export CHECK_TURNS=$PWD/$turns   # scripts/tests.py takes its turns there too
# at the end of a job, also of one that has failed
collect() {
  local r=$? pid out
  for pid out in $answers; do wait $pid || true; cat $out; grep -q '^ok' $out || r=1; done
  finish $sysparams[pid]   # a synth that a failed check has left playing
  exit $r
}
ids=()
for j in $jobs; do ( asked=0 answers=(); trap collect EXIT; $j; : > target/check/jobs/$j.done ) > target/check/$j.txt 2>&1 & ids+=$!; done
failed=(); # one that stopped early may still end well: an unset variable ends zsh's subshell so
for j in $jobs; do wait ${ids[1]} && [[ -e target/check/jobs/$j.done ]] || failed+=$j; shift ids; done
for j in $jobs; do cat target/check/$j.txt; done
(( $#failed == 0 )) || { for j in $failed; do grep FAIL target/check/$j.txt || { echo "FAIL $j stopped early:"; tail -3 target/check/$j.txt; }; done; echo "failed: $failed"; exit 1; }
(( ! part )) || { step "ONLY A PART was checked, and passed: $*"; print -l "left out:" "  "$^left "scripts/check.sh without a name checks everything"; exit; }
step "all checks passed"
