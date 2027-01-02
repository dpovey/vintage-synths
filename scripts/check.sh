#!/bin/zsh
# Everything that can be checked without Logic, a keyboard or ears. Its test windows open behind the desktop picture; no sound.
#   scripts/check.sh                     all of it. GitHub does that before a merge to main (CONTRIBUTING.md, "Checked by GitHub"): here only for what can't be pushed
#   scripts/check.sh phasese68 wahdu82   only these: a plug-in with its tests and its jobs; another crate's tests; or a job, by its name below
#   scripts/check.sh --part mac-1        one of the parts that GitHub runs side by side (scripts/parts.py lists them); together they are all of it
#   scripts/check.sh --compile mac-1     only what that part compiles: the same command with --part then finds it ready
#   scripts/check.sh --mac               only what GitHub's computers can't do, for a branch whose tests have passed there
#   scripts/check.sh --changed           only what this branch can have changed since it left origin/main, or since a commit with --changed=REF (scripts/choose.py says how it knows)
# The documents and the website's sources are checked each time. A part ends with a list of what it left out.
set -euo pipefail
cd "${0:A:h}/.."
source scripts/kache.sh; source scripts/ended.sh
mkdir -p target/check
# Two runs in this worktree would write the same files. (In different ones they can run at the same time.) The system lets the lock go when its owner ends.
zmodload zsh/system; : >> target/check/lock
zsystem flock -t 0 target/check/lock 2>/dev/null || { echo "waiting for another scripts/check.sh that uses ${PWD}/target/check"; zsystem flock target/check/lock; }
# What it has started ends with it. (Nothing can see to that after a kill -9.)
finish() { local c; for c in $(pgrep -P $1); do finish $c; kill $c 2>/dev/null || true; done; }
trap 'finish $$; exit 143' TERM HUP
rm -rf target/check/jobs; mkdir -p target/check/jobs
SECONDS=0
put() { (( $2 < 1 )) || repeat $2; do print -nu $1 +; done; }   # so many turns into a pipe
step() { printf '%-60s %3d s\n' "$1" $SECONDS; }
P=(plugins/*/bundle.env(:h:t))   # one without a bundle.env isn't ready to be shown: only its tests run
part=0 app=1 board=1 crates=() chosen=() left=() first=() some= share= articles=(learn/*/article.html(:h:t)) kinds=(claims faults figures against_ngspice)
(( ! $# )) || { set_by=$(if [[ $1 == --(part|compile) ]]; then scripts/parts.py --set "${@:2}"; elif [[ $1 == --mac ]]; then scripts/parts.py --set ours; else scripts/choose.py "$@"; fi) || exit 1; some=--some; eval $set_by; }
[[ ${1:-} == --(part|compile|mac) ]] && named=1 || { named=0 whole=$(( ! part )) hosts=$(( $#P > 0 )); }
# A plug-in whose checks are missing, empty or misnamed would pass
for p in $P; do grep -qsE '^ *use ' plugins/$p/checks.sh || { echo "FAIL $p has no plugins/$p/checks.sh with a line \"use NAME SUBTYPE\""; exit 1; }; done
for f in plugins/*/*check*(.N); do [[ ${f:t} == checks(|-*).sh ]] || { echo "FAIL $f isn't run: call it checks.sh or checks-WHAT.sh"; exit 1; }; done
compile_tests() { scripts/tests.py --build $crates; }
compile_plugins() {
  (( ! $#P )) || cargo build --release -p${^P} --features ${(j:,:)${P/%//plugin}} || return 1
  for p in $P; do scripts/bundle.sh $p --built || return 1; done
  (( ! app )) || scripts/app.sh || return 1
  (( ! board )) || scripts/pedalboard.sh
}
compile_windows() {
  local some=($P $crates) which=(--workspace) features=(); (( whole )) || which=(-p${^${(u)some}})
  (( ! $#P )) || features=(--features ${(j:,:)${P/%//plugin}})
  CLAP_WRAPPER_NO_CPP=1 cargo check $which $features --target x86_64-pc-windows-msvc
}
# the libraries of the Mac's plug-ins, whatever computer this is
no_gpl() {
  local p tree which=(-p${^P}); (( ! app )) || which+=-psynth-app; (( ! board )) || which+=-psynth-pedalboard
  for p in $which; do
    tree=$(cargo tree --target aarch64-apple-darwin $p ${${p:#-psynth-(app|pedalboard)}:+--features=plugin} -e normal --prefix none -f '{p} {l}') || { echo "FAIL cargo tree ${p#-p}"; exit 1; }
    ! grep -vE 'LGPL.* OR |MIT' <<< $tree | grep GPL || { echo "FAIL GPL code in ${p#-p}"; exit 1; }
  done
}
documents() { scripts/docs.py; }
if (( ! named )); then
first=(documents)
(( part && ! $#crates )) || first+=compile_tests
(( part && ! $#P && ! app && ! board )) || first+=(compile_plugins no_gpl)
# if Rust has that target (rustup target add x86_64-pc-windows-msvc)
if (( $#first > 1 )); then [[ -d "$(rustc --print sysroot)/lib/rustlib/x86_64-pc-windows-msvc/lib" ]] && first+=compile_windows || echo "skip Windows: rustup target add x86_64-pc-windows-msvc"; fi
fi
# the processor time of a job and of all it started, for the list at the end
cost() { times > target/check/jobs/$1.times; awk -v j=$1 '{ for (i = 1; i <= 2; i++) { split($i, t, /[ms]/); s += 60 * t[1] + t[2] } } END { printf "%5d s  %-16s ended at %d s\n", s, j, t1 }' t1=$SECONDS target/check/jobs/$1.times > target/check/jobs/$1.cost; }
costs() { local all=(target/check/jobs/*.cost(N)); (( ! $#all )) || { echo "processor time, the dearest first:"; sort -rn $all | sed -n 1,12p; }; }
# runs functions at the same time, and prints what the failed ones said
together() {
  local j ids=() bad=0
  for j in $@; do ( trap "cost $j" EXIT; $j ) > target/check/$j.txt 2>&1 & ids+=$!; done
  for j in $@; do ended ${ids[1]} || { grep -A6 -E '^error|FAIL|panicked' target/check/$j.txt || tail -20 target/check/$j.txt; echo "FAIL $j"; bad=1; }; shift ids; done
  return $bad
}
use() { DYLIB=target/bundle/$1.component/Contents/MacOS/$1; SUB=$2; echo "-- $1"; }
# What works a core hard waits for its turn: there are sixteen over all jobs, or as many as this run has cores. Who needs several goes through
# the door alone while collecting them, or two would each wait for the other's
turn() { local r=0 n=1 t; [[ $1 != <-> ]] || { n=$1; shift; }
  if (( n > 1 )); then read -k 1 -u 5 t; read -k $n -u 6 t; print -nu 5 +; else read -k 1 -u 6 t; fi
  "$@" || r=$?; print -nu 6 $t; return $r; }
# for what starts several of its own: a quarter of the turns
cores=${SYNTH_CORES:-16} one=(); [[ -z ${SYNTH_CORES:-} ]] || one=(env SYNTH_CORES=1)
early=$(( cores / 4 )) a_few=$(( cores < 8 ? 1 : cores / 4 ))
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

# every synth's effects: there, off to begin with, and heard; with two places on the panel, its button opens the board, where the reverb's switch works
has_effects() {
  [[ $(host info | grep -cE '^  FX (EQ|Compressor|Drive|Phase|Pitch|Chorus|Echo|Reverb) +0\.\.1 now 0$|^  FX Echo Note +0\.\.14 now 0$') -eq 9 ]] && echo "ok   effects are there and off" || { echo "FAIL effects of $SUB"; exit 1; }
  host set 'FX EQ=1' set 'FX EQ Bass=0.3' set 'FX Drive=1' set 'FX Drive Drive=0.8' set 'FX Chorus=1' set 'FX Chorus Rate=0.7' set 'FX Echo=1' set 'FX Echo Time=0.6' set 'FX Reverb=1' set 'FX Reverb Mix=0.4' \
    set 'FX Compressor=1' set 'FX Compressor Ratio=0.9' set 'FX Echo Note=5' set 'FX Pitch=1' set 'FX Pitch Left=0.6' run .1 state
  (( ! $# )) || expect 'FX Reverb = 1.0000' open click $1 $2 click $3 $4 get 'FX Reverb'
}
# groups of checks, side by side, each in its own windows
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
export SYNTH_TIMEOUT=60
# waits until the synth in process $pid can be reached; then $s speaks to it
answers() {
  local end=$((SECONDS + 120)); s=(scripts/synth --to $pid)
  until $s get cutoff >/dev/null 2>&1; do kill -0 $pid && ((SECONDS < end)) || { echo "FAIL no synth in process $pid"; kill $pid; exit 1; }; sleep .1; done
}
# finer steps, chosen by QUALITY or by the host for a bounce, as Logic asks for one: without a new start, and whatever QUALITY says. "$@" plays something
finer() { local d=target/check/$j-finer; mkdir -p $d
  host "$@" run .3 raw $d/live > /dev/null; host set Quality=1 "$@" run .3 raw $d/fine > /dev/null
  host offline 1 "$@" run .3 raw $d/ahead > /dev/null; host offline 1 set Quality=1 "$@" run .3 raw $d/both > /dev/null
  host offline 1 offline 0 "$@" run .3 raw $d/again > /dev/null
  cmp -s $d/ahead $d/both && cmp -s $d/live $d/again && ! cmp -s $d/live $d/fine && ! cmp -s $d/live $d/ahead && ! cmp -s $d/fine $d/ahead && [[ -s $d/live ]] \
    && echo "ok   finer steps" || { echo "FAIL finer steps"; exit 1; }; }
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
effects() {
use Poly-S78 Po78
# the board of effects, on one synth: its switches and knobs work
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
# An effect whose tail follows its settings. `tail_told A B NAME=VALUE`: the host may ask for the tail, A, before the first block, and with this setting it is B:
# the host is told so, outside a render; once if nothing else changes; and while a knob turns in 40 steps, over about a second, at most ten times a second and
# always of the last value. The limit follows the clock, as a busy Mac takes longer over the 40 steps.
tail_told() {
  local a="$1" b="$2" k="$3" got=() turn=() i s
  told() { host "$@" | sed -n 's/^tail \(.*\) s$/\1/p; s/^told its tail \(.*\) times, last \(.*\) s$/\1 \2/p; s/^clock \(.*\) s$/\1/p' | tr '\n' ' '; }
  got=($(told info run .1 info set $k run .1 info run .3 info))   # each time: the tail, how often told, what the tail then was, and the time
  [[ $got[1] == ${~a} && $got[2] == 0 && $got[5] == ${~a} && $got[9] == ${~b} && $got[11] == $got[9] && $(( got[10] - got[6] )) == 1 && $got[14] == $got[10] ]] || { echo "FAIL $SUB $k: wanted a tail of $a, then to be told once of $b, got $got"; exit 1; }
  for ((i = 1; i <= 40; i++)); do turn+=(set ${k%%=*}=$(( i / 40. * ${k#*=} )) run .02 wait .02); done
  got=($(told run .1 info $turn info)); i=$(( got[6] - got[2] )) s=$(printf %.2f $(( got[8] - got[4] )))
  [[ $got[7] == ${~b} && $got[5] == $got[7] ]] && (( i >= 1 && i <= 10 * s + 2 )) && echo "ok   $SUB tells its tail: $got[1] s, then $got[7]; $i times while the knob turned for $s s" || { echo "FAIL $SUB while the knob turned for $s s: $i times, $got"; exit 1; }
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
scripts/release/ids.py target/check/order-now.txt --order $some
}
# what the others can't see, with one plug-in to a process
panels() {
echo "-- all in one host"
source scripts/bundles.sh
local p b=(); for p in $P; do named $p; b+=target/bundle/$NAME.component; done
turn $one scripts/own_names.py check $b; turn target/panels $b 2>/dev/null | grep -v clap-wrapper
# the wrapper's part of it is the same in all
for p in ${P[1,3]}; do named $p; turn target/vst3view target/bundle/$NAME.component/Contents/MacOS/$NAME 2>/dev/null | grep '^ok\|^FAIL\|^skip' || { echo "FAIL $p: its VST3's panel isn't taken out and put back"; exit 1; }; done
}
closing() {
use Mono-R82 Mo82
# Freed memory is overwritten, so that using it shows. The graphics driver takes and returns some 95 MB when it likes; panels that stayed would take over 400.
local got; got=$(MallocScribble=1 host reopen 24 600 255 | tail -1) || got="the host ended: $got"
[[ $got =~ '^reopen: 0 views and 0 contexts left, (-?[0-9.]+) MB more, (-?[0-9.]+) of it on the heap$' ]] && (( match[1] < 200 && match[2] < 3 )) && echo "ok   closed panels leave memory: $got" || { echo "FAIL closed panels stay in memory: $got"; exit 1; }
# A panel stays open while a host changes the rate or the block size, and works: before the unit is ready again, and after (F-2079)
expect 'Cutoff = 0.8500' open idle rate 96000 512 drag 701 142 -16 get Cutoff
expect 'Cutoff = 0.8500' open idle drag 701 142 -16 wait .3 get Cutoff
expect 'Cutoff = 0.8500' open idle drag 701 142 -16 rate 44100 1024 get Cutoff
expect 'Cutoff = 0.5500' open idle set Cutoff=.3 wait .3 drag 701 142 -16 wait .3 get Cutoff
# and a knob held meanwhile is let go for the host too, or it would take it for held from then on
expect 'touches = 1 begun, 1 ended' touches open hold 701 142 0 -16 idle rate 96000 512 drop touches
expect 'touches = 1 begun, 1 ended' touches open hold 701 142 0 -16 idle drop wait .3 rate 96000 512 touches
expect 'touches = 1 begun, 1 ended' touches open idle hold 701 142 0 -16 wait .3 rate 96000 512 drop touches
}
# a program needs both to ask for the microphone, which to macOS every input is
allowed_to_hear() {
  plutil -extract NSMicrophoneUsageDescription raw "$1/Contents/Info.plist" > /dev/null && codesign -d --entitlements - --xml "$1" 2>/dev/null | grep -q com.apple.security.device.audio-input
}
app() {
echo "-- the app"
for p in $P; do grep -qE 'KIND=(effect|vocoder)' plugins/$p/bundle.env || grep -qE "^    $p [A-Za-z]+,$" app/src/synths.rs || { echo "FAIL $p is not in app/src/synths.rs"; exit 1; }; done
# with no sound device, every synth's panel in turn, each looked for in the window's real picture (F-2078); then one is set and played from outside, and is as it was left the next time
APP="target/Vintage Synths.app/Contents/MacOS/Vintage Synths"; D=target/check/app; rm -rf $D
allowed_to_hear "target/Vintage Synths.app" || { echo "FAIL macOS wouldn't let the app hear a voice"; exit 1; }
local tour=$("$APP" --silent --data $D --tour --for 6)
[[ $tour =~ 'bar drawn over ([0-9]+) of ([0-9]+) synths'$'\n' && $match[1] == $match[2] ]] && echo "ok   the bar over every panel" || { echo "FAIL the tour: $tour"; exit 1; }
if [[ $tour == *'no picture of the window'* ]]; then echo "skip whether every panel shows: the system gives no picture of the window"
elif [[ $tour =~ 'panel seen of ([0-9]+) of ([0-9]+) synths'$'\n' && $match[1] == $match[2] ]]; then echo "ok   every panel shows"
else echo "FAIL a panel's place stays empty: $tour"; exit 1; fi
# it runs until this end of the pipe is closed
rm -f $D.pipe; mkfifo $D.pipe
"$APP" --silent --data $D --synth polys78 --piped < $D.pipe > target/check/app-run.txt & local pid=$!; exec 8> $D.pipe
answers
$s set cutoff=0.25; $s play "60+64:.5"; exec 8>&-; ended $pid
[[ $(<target/check/app-run.txt) == 'peak 0.'[1-9]* ]] && echo "ok   scripts/synth: $(<target/check/app-run.txt)" || { echo "FAIL the app played nothing"; exit 1; }
"$APP" --silent --data $D --piped < $D.pipe > /dev/null & pid=$!; exec 8> $D.pipe
answers
[[ $($s get cutoff) == 'cutoff '*' 0.25 '* && $(scripts/synth list) == *"Poly-S78, process $pid"* ]] && echo "ok   settings are kept" || { echo "FAIL settings are lost"; exit 1; }
exec 8>&-; ended $pid
}
# its window, with devices that don't exist: no input is opened and nothing is heard. Its tests do the rest without a window
pedalboard() {
echo "-- the pedalboard"
local B="target/Vintage Pedalboard.app" d=target/check/pedalboard said; rm -rf $d; mkdir -p $d
allowed_to_hear "$B" \
  && echo "ok   it may ask for the guitar" || { echo "FAIL macOS wouldn't let it hear a guitar"; exit 1; }
said=$("$B/Contents/MacOS/Vintage Pedalboard" --made-up --background --data $d/data --every --picture $d/board.png --for 4)
[[ $said =~ 'load ([0-9.]+) %, ([0-9]+) of ([0-9]+) panels drawn' ]] && (( match[3] > 0 && match[2] == match[3] && match[1] > 0 )) && [[ -s $d/board.png ]] && echo "ok   $said" || { echo "FAIL its window: $said"; exit 1; }
}
# an effect's last run, by what it printed
through() { local want="$1"; shift; local got=$(host "$@" | grep '^run' | tail -1); [[ $got == ${~want} ]] && echo "ok   $SUB:${got#run}" || { echo "FAIL wanted $want, got $got"; exit 1; }; }
units() { scripts/tests.py ${share:+--share=$share} $crates; }
reads() { scripts/choose.py --audit && scripts/choose_tests.py 2>&1 | sed 's/^FAILED/FAIL/'; }
tools() { local t; for t in public articles tested; do scripts/${t}_tests.py 2>&1 | sed 's/^FAILED/FAIL/'; done; }
site() { site/build.py --check; }
# each circuit's parts are written once, in circuits/: the drawings are held to them, and no new ones are typed into a program
parts() {
  command -v node > /dev/null || { skip "the circuits' parts: brew install node"; return; }
  local out; out=$(NODE_NO_WARNINGS=1 node learn/checks/parts.mjs 2>&1) && echo "ok   the circuits' parts: $out" || { echo "$out"; echo "FAIL the circuits' parts: circuits/README.md"; exit 1; }
}
fxmatch() {
  command -v ngspice > /dev/null && command -v uv > /dev/null || { skip "fxmatch: brew install ngspice uv"; return; }
  local i ids=() bad=0 d=target/check/jobs/fxmatch
  for i in 1 2 3; do turn $one scripts/fxmatch_tests.py --part $i/3 > $d.$i.txt 2>&1 & ids+=$!; done
  for i in 1 2 3; do ended ${ids[1]} || bad=1; shift ids; sed 's/^FAILED/FAIL/' $d.$i.txt; done
  return $bad
}
# what a run on GitHub must not leave out is there, or it fails
skip() { echo "skip $*"; [[ -z ${GITHUB_ACTIONS:-} ]] || { echo "FAIL not on GitHub"; exit 1; }; }
# the articles about the originals: their drawings, numbers, figures, and the solver against ngspice. All side by side; scripts/articles.py knows which would only repeat themselves
learn() {
  command -v node > /dev/null || { skip "the articles: brew install node"; return; }
  local a c pid bad=0; local -A parts; export CHECK=1 NODE_NO_WARNINGS=1
  for a in $articles; do
    turn node learn/build.mjs $a || { echo "FAIL $a"; bad=1; }
    for c in $kinds; do
      [[ $c != *ngspice* ]] || command -v ngspice > /dev/null || { skip "$a against ngspice: brew install ngspice"; continue; }
      scripts/articles.py asks $a $c || { about $a $c > target/check/jobs/$a-$c.txt 2>&1 & pid=$!; parts[$a-$c]=$pid; }
    done
  done
  for a in ${(k)parts}; do ended $parts[$a] || bad=1; cat target/check/jobs/$a.txt; done
  (( ! bad )) || exit 1
}
about() {
  local script=learn/checks/${2%%.*}.mjs on=($1) out n=$a_few; [[ $2 != *.* ]] || on+=${2#*.}; [[ $2 != claims ]] || script=learn/$1/claims.mjs on=()   # with a name it works out only that number
  # the long ones: with one article each has half the cores, and alone all of them
  [[ $2 != *(ngspice|figures)* ]] || (( $#articles > 1 || cores < 4 )) || n=$(( $#kinds > 1 ? cores / 2 : cores ))
  out=$(turn $n env SYNTH_CORES=$n node $script $on 2>&1) && echo "ok   $1: $2" || { echo "$out"; echo "FAIL $1: $2"; return 1; }
  scripts/articles.py keep $1 $2
}
# the guide: a page for each part, and the path through all of them
guide() {
  command -v node > /dev/null || { skip "the guide: brew install node"; return; }
  local a c out; export CHECK=1 NODE_NO_WARNINGS=1
  out=$(turn node learn/checks/path.mjs 2>&1) && echo "ok   the guide's path" || { echo "$out"; echo "FAIL the guide's path"; exit 1; }
  for a in learn/guide/*/article.html(:h:t); do
    turn node learn/build.mjs guide/$a || { echo "FAIL guide/$a"; exit 1; }
    for c in claims guide faults ngspice; do
      case $c in
        claims) out=$(turn node learn/guide/$a/claims.mjs 2>&1) ;;
        guide) out=$(turn node learn/checks/guide.mjs $a 2>&1) ;;
        faults) [[ -e learn/guide/$a/circuits.js ]] || continue; out=$(turn node learn/checks/faults.mjs guide/$a 2>&1) ;;
        ngspice) [[ -e learn/guide/$a/ngspice.mjs ]] || continue; command -v ngspice > /dev/null || { skip "guide/$a against ngspice: brew install ngspice"; continue; }
          out=$(turn $a_few env SYNTH_CORES=$a_few node learn/checks/against_ngspice.mjs guide/$a 2>&1) ;;
      esac && echo "ok   guide/$a: $c" || { echo "$out"; echo "FAIL guide/$a: $c"; exit 1; }
    done
  done
}
# a plug-in's own stand beside it: plugins/ID/checks.sh is the job ID, and checks-midi.sh there the job ID-midi. A function above works too, if it is named here
nothing_built=(tools site fxmatch parts learn guide)
jobs=(glow effects formats order panels closing app pedalboard units reads tools site fxmatch parts learn guide)
for f in plugins/*/checks*.sh; do own=${f:h:t}${${f:t:r}#checks}; functions[$own]="source $f"; jobs+=$own; done
(( ! part )) || jobs=($chosen)
[[ ${1:-} != --compile ]] || jobs=()
rm -f target/check/{turns,door}-jobs; mkfifo target/check/{turns,door}-jobs; exec 6<>target/check/turns-jobs 5<>target/check/door-jobs; print -nu 5 +; export CHECK_TURNS=$PWD/target/check/turns-jobs   # scripts/tests.py takes its turns there too
# at the end of a job, also of one that has failed
collect() {
  local r=$? pid out
  for pid out in $answers; do ended $pid || true; cat $out; grep -q '^ok' $out || r=1; done
  cost $j
  finish $sysparams[pid]   # a synth that a failed check has left playing
  exit $r
}
start() { local j pid; for j in $@; do ( asked=0 answers=(); trap collect EXIT; $j; : > target/check/jobs/$j.done ) > target/check/$j.txt 2>&1 & pid=$!; ids[$j]=$pid; done; }   # zsh takes $! in ids[$j]=$! for text
typeset -A ids
# First everything is compiled: the tests, the plug-ins with the app, and a check for Windows, at the same time. What needs nothing compiled starts beside
# that, with a quarter of the turns; the rest of them come when the compilers have ended.
at_once=(${jobs:*nothing_built}); (( $#first && $#at_once )) || early=0
# cargo takes a turn from this pipe for each job after its first, as from make, so all of them never run more than six between them.
# A machine that hands out its cores to several such runs says with SYNTH_CORES how many this one has, and may give it a pipe that they share.
# (make before 4.4, which is the Mac's own, has another sort of pipe: then this run has its own too.)
cargos=${#${(M)first:#compile_*}}; (( cargos )) || cargos=1
turns=target/check/turns; : ${MAKEFLAGS:=}; shared=${${(M)MAKEFLAGS:#*jobserver-auth=fifo:*}:+1}; rm -f $turns; mkfifo $turns
if [[ -n $shared ]]; then   # each cargo has a turn as it is, and this run has one
  exec 7<>${${MAKEFLAGS##*fifo:}%% *}; (( take = cargos - 1 + early, ${SYNTH_CORES:-0} > take && take )) && read -k $take -u 7 kept
else
  exec 7<>$turns; put 7 $(( ${SYNTH_CORES:-6} - cargos - (${SYNTH_CORES:-0} ? early : 0) ))
  export MAKEFLAGS="-j${SYNTH_CORES:-6} --jobserver-auth=fifo:$PWD/$turns"
fi
put 6 $early; start $at_once
if (( hosts )); then
clang -O2 -fobjc-arc -framework AppKit -framework AudioToolbox -framework AudioUnit -framework CoreAudioKit scripts/auhost.m -o target/auhost
clang -O2 -Wall -fobjc-arc -framework AppKit -framework AudioToolbox -framework AudioUnit -framework CoreAudioKit scripts/panels.m -o target/panels
clang++ -std=c++17 -O1 -I vendor/clap-wrapper/external/clap/include -I vendor/clap-wrapper/external/vst3sdk scripts/formats.cpp -o target/formats
clang++ -std=c++17 -O1 -Wno-deprecated-declarations -x objective-c++ -fobjc-arc -I vendor/clap-wrapper/external/vst3sdk scripts/vst3view.cpp -framework AppKit -o target/vst3view
fi
(( ! $#first )) || together $first || { finish $$; costs; exit 1; }
[[ -n $shared ]] && print -nu 7 ${kept:-} || unset MAKEFLAGS; exec 7>&-
[[ ${1:-} != --compile ]] || { step "compiled for $2, and nothing checked"; exit; }
step "ok   ${${(M)first:#compile_*}:+compiles${${(M)first:#*windows}:+, for Windows too}; }${${(M)first:#no_gpl}:+no GPL code; }${(M)first:#documents}"
put 6 $(( cores - early )); start ${jobs:|at_once}
failed=(); # one that stopped early may still end well: an unset variable ends zsh's subshell so
for j in $jobs; do ended $ids[$j] && [[ -e target/check/jobs/$j.done ]] || failed+=$j; done
for j in $jobs; do cat target/check/$j.txt; done
(( $#failed == 0 )) || { for j in $failed; do grep FAIL target/check/$j.txt || { echo "FAIL $j stopped early:"; tail -3 target/check/$j.txt; }; done; costs; echo "failed: $failed"; exit 1; }
costs
(( ! part )) || { step "ONLY A PART was checked, and passed: $*"; print -l "left out:" "  "$^left "scripts/check.sh without a name checks everything"; exit; }
step "all checks passed"
