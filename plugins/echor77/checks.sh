# What scripts/check.sh tries with this plug-in, with its functions
use Echo-R77 aufx:Er77
# the sound itself goes through at its own loudness; without it, only what the tape plays later; and nothing after the tail
for SUB in aufx:Er77 aufx1:Er77 aufx11:Er77; do
  through '*peak 0.0000 *' set Direct=0 set 'Single Delay=1' tone 440 .2 run .2 run .1
  through '*peak 0.09* *' set Direct=0 set 'Single Delay=1' tone 440 .2 run .4 run .2
  through '*peak 0.(199|200)* *' set Echo=0 tone 440 .2 run .5 run .5
  through '*peak 0.0000 *' set 'Single Delay=1' tone 440 .2 run .5 tone 0 0 run 1 run .5
done
SUB=aufx11:Er77; through '*L-R 0.0000 *' set Chorus=1 set 'Reverb Volume=.5' tone 440 .2 run .5 run 1
SUB=aufx:Er77
# A+B is the same on both sides; A / B is the two jacks, where the chorus is turned round on one
through '*L-R 0.0000 *' set Chorus=1 tone 440 .2 run .5 run .5
through '*L-R 0.[01]*[1-9]* *' set Chorus=1 set Outputs=1 tone 440 .2 run .5 run .5
# how long it sounds on: a repeat, several, and for ever once the echo may run away by itself
tail_is() { local want="$1"; shift; local got=$(host "$@" tone 440 .3 run .1 info | grep '^tail'); [[ $got == "tail "${~want}" s" ]] && echo "ok   $got" || { echo "FAIL wanted a tail of $want, got $got"; exit 1; }; }
tail_is '0.[45]*' set 'Single Delay=1'
tail_is '<8-20>.*' set Intensity=.35
tail_is '<1000->.*' set Intensity=.6
tail_is '<1000->.*' set 'Sound On Sound=1'
tail_told '<0-20>.*' '<1000->.*' Intensity=.6
# a tone that starts inside a host's block comes back after REPEAT TIME, or after a note of the song: the silence before it is cut into steps of 20 ms
comes() { local want="$1"; shift; local a=() i; for ((i = 0; i < 40; i++)); do a+=(run .02133); done
  local got=$(host set Direct=0 set 'Single Delay=1' "$@" tone 440 .3 $a | sed -n 's/^run 0.02.*peak \([^ ]*\).*/\1/p' | awk '$1 > 0.02 {print NR; exit}')
  [[ $got == ${~want} ]] && echo "ok   comes back in step $got" || { echo "FAIL wanted step $want, got $got"; exit 1; }; }
comes '1[56]'                                              # 320 ms
comes '1[01]' set 'Repeat Time=0'                            # 210 ms
comes '1[23]' set Sync=6 tempo 120                           # an eighth, 250 ms, from the third head
comes '1[23]' set Sync=6 set Mode=1 tempo 120                # and from the second
# the same sound each time, as Logic renders it ahead and live
same() { local d=target/check/echor77; mkdir -p $d; host "$@" raw $d/1 >/dev/null; host offline 1 "$@" raw $d/2 >/dev/null; cmp -s $d/1 $d/2 && [[ -s $d/1 ]] && echo "ok   the same twice" || { echo "FAIL not the same twice"; exit 1; }; }
same set Chorus=1 set 'Reverb Volume=.5' set Wear=1 set Mode=5 tone 440 .3 run .3 tone 0 0 run 2
host set Input=.6 set Mode=5 set Chorus=1 set Direct=0 set 'Single Delay=1' set 'Sound On Sound=1' set Outputs=1 set Sync=3 set 'Repeat Time=.7' set Bass=.3 set Treble=.8 set Wear=.5 tone 440 .3 run .1 state
expect 'Input = 0.[6-9]*' open drag 77 224 -30 get Input
expect 'Direct = 0.0000' open click 77 366 get Direct
expect 'Chorus Intensity = 0.[6-9]*' open drag 176 224 -30 get 'Chorus Intensity'
expect 'Chorus = 1.0000' open click 176 366 get Chorus
expect 'Mode = 5.0000' open click 327 224 get Mode
expect 'Mode = 0.0000' open click 257 224 get Mode
expect 'Echo Volume = 0.[6-9]*' open drag 412 224 -30 get 'Echo Volume'
expect 'Repeat Time = 0.[3-9]*' open drag 518 224 -30 get 'Repeat Time'
expect 'Intensity = 0.[4-9]*' open drag 624 224 -30 get Intensity
expect 'Echo = 0.0000' open click 292 366 get Echo
expect 'Sound On Sound = 1.0000' open click 375 366 get 'Sound On Sound'
expect 'Sync = [1-9]*.0000' open drag 458 366 -30 get Sync
expect 'Single Delay = 1.0000' open click 541 366 get 'Single Delay'
expect 'Wear = 0.[1-9]*' open drag 624 366 -30 get Wear
expect 'Reverb Volume = 0.[1-9]*' open drag 735 224 -30 get 'Reverb Volume'
expect 'Bass = 0.[6-9]*' open drag 832 224 -30 get Bass
expect 'Treble = 0.[6-9]*' open drag 920 224 -30 get Treble
expect 'Outputs = 1.0000' open click 901 366 get Outputs
expect 'Outputs = 0.0000' open click 901 366 run .1 click 851 366 get Outputs
host open tone 440 .2 set Chorus=1 set Mode=5 run 2 shot target/check/echor77.png
