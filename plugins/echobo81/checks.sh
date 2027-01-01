# What scripts/check.sh tries with this plug-in, with its functions
use Echo-Bo81 aufx:Eb81
# the sound itself goes through half a decibel softer, and the echo comes later; the foot switch leaves only the sound itself; and nothing after the tail
for SUB in aufx:Eb81 aufx1:Eb81 aufx11:Eb81; do
  through '*peak 0.1[89]* *' set Echo=0 set Intensity=0 tone 440 .2 run .3 run .2
  through '*peak 0.1[89]* *' set On=0 set Echo=1 set Intensity=1 tone 440 .2 run .5 run .5
  through '*peak 0.[2-9]* *' set Echo=1 set Intensity=0 tone 440 .2 run .5 run .5
  through '*peak 0.0000 *' set Intensity=0 tone 440 .2 run .5 tone 0 0 run 2.5 run .5
done
SUB=aufx:Eb81
# how long it sounds on: one echo, several, and for ever once it may run away by itself
tail_is() { local want="$1"; shift; local got=$(host "$@" tone 440 .3 run .1 info | grep '^tail'); [[ $got == "tail "${~want}" s" ]] && echo "ok   $got" || { echo "FAIL wanted a tail of $want, got $got"; exit 1; }; }
tail_is '1.[1-9]*' set Intensity=0
tail_is '[2-9].*' set Intensity=.3
tail_is '<1000->.*' set Intensity=1
# as it comes it always dies, wherever REPEAT RATE is
for r in 0 .5 .8 .9 1; do tail_is '[1-9].*' set "Repeat Rate=$r"; done
tail_is '0.*' set Intensity=1 set On=0
# a tone that starts inside a host's block comes back after REPEAT RATE's time, or after a note of the song. The echo is what the same without it lacks, so ECHO is up and the tone short:
# the silence after it is cut into steps of 21 ms
comes() { local want="$1"; shift; local a=() i; for ((i = 0; i < 20; i++)); do a+=(run .02133); done
  local got=$(host set Echo=1 set Intensity=0 "$@" tone 1000 .3 run .01 tone 0 0 run .005 $a | sed -n 's/^run 0.02.*peak \([^ ]*\).*/\1/p' | awk '$1 > 0.02 {print NR; exit}')
  [[ $got == ${~want} ]] && echo "ok   comes back in step $got" || { echo "FAIL wanted step $want, got $got"; exit 1; }; }
comes '1[123]'     # 250 ms
comes '1[345]' set 'Repeat Rate=0'     # 299 ms
comes '1' set 'Repeat Rate=1'     # 18 ms
comes '1[123]' set 'Repeat Rate=1' set Sync=6 tempo 120     # an eighth, 250 ms
# turned under a sound: its last echo is over after the new time, 18 ms instead of 299, or still to come
through '*peak 0.00*' set Echo=1 set Intensity=0 set 'Repeat Rate=0' tone 440 .2 run .5 set 'Repeat Rate=1' run .6 tone 0 0 run .1 run .1
through '*peak 0.[1-9]*' set Echo=1 set Intensity=0 set 'Repeat Rate=1' tone 440 .2 run .5 set 'Repeat Rate=0' run .6 tone 0 0 run .1 run .1
# the same sound each time, as Logic renders it ahead and live
same() { local d=target/check/echobo81; mkdir -p $d; host "$@" raw $d/1 >/dev/null; host offline 1 "$@" raw $d/2 >/dev/null; cmp -s $d/1 $d/2 && [[ -s $d/1 ]] && echo "ok   the same twice" || { echo "FAIL not the same twice"; exit 1; }; }
same set Echo=.8 set Intensity=.8 tone 440 .3 run .3 tone 0 0 run 2
host set 'Repeat Rate=.7' set Echo=.3 set Intensity=.7 set Sync=3 set On=0 tone 440 .3 run .1 state
expect 'Repeat Rate = 0.[2-9]*' open drag 152 88 -30 get 'Repeat Rate'
expect 'Echo = 0.[89]*' open drag 238 88 -30 get Echo
expect 'Intensity = 0.[5-9]*' open drag 324 88 -30 get Intensity
expect 'Sync = [1-9]*.0000' open drag 410 88 -30 get Sync
expect 'On = 0.0000' open click 280 402 get On
host open tone 440 .5 run .5 shot target/check/echobo81.png
