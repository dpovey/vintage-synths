# What scripts/check.sh tries with this plug-in, with its functions
use Echo-Eh78 aufx:Ee78
# the sound itself goes through at its own loudness, and the echo comes later; BLEND up leaves only that; and nothing after the tail
for SUB in aufx:Ee78 aufx1:Ee78 aufx11:Ee78; do
  through '*peak 0.0000 *' set Blend=1 set Feedback=0 tone 440 .2 run .3 run .02
  through '*peak 0.[12]* *' set Blend=1 set Feedback=0 tone 440 .2 run .5 run .2
  through '*peak 0.[12]* *' set On=0 tone 440 .2 run .5 run .5
  through '*peak 0.0000 *' set Feedback=0 tone 440 .2 run .5 tone 0 0 run 2.5 run .5
done
SUB=aufx:Ee78
# the same on both sides, or the dry sound left and the mix right
through '*L-R 0.0000 *' set Depth=1 tone 440 .2 run .5 run .5
through '*L-R 0.[0-9]*[1-9]* *' set Depth=1 set Outputs=1 tone 440 .2 run .5 run .5
# how long it sounds on: one echo, several, and for ever once it may run away by itself
tail_is() { local want="$1"; shift; local got=$(host "$@" tone 440 .3 run .1 info | grep '^tail'); [[ $got == "tail "${~want}" s" ]] && echo "ok   $got" || { echo "FAIL wanted a tail of $want, got $got"; exit 1; }; }
tail_is '1.[5-9]*' set Feedback=0
tail_is '[3-9].*' set Feedback=.6
tail_is '<1000->.*' set Feedback=1
# a tone that starts inside a host's block comes back after DELAY, or after a note of the song: the silence before it is cut into steps of 21 ms
comes() { local want="$1"; shift; local a=() i; for ((i = 0; i < 40; i++)); do a+=(run .02133); done
  local got=$(host set Blend=1 set Feedback=0 "$@" tone 440 .3 $a | sed -n 's/^run 0.02.*peak \([^ ]*\).*/\1/p' | awk '$1 > 0.02 {print NR; exit}')
  [[ $got == ${~want} ]] && echo "ok   comes back in step $got" || { echo "FAIL wanted step $want, got $got"; exit 1; }; }
comes 1[78]                                                # 350 ms
comes [23] set Delay=0                                     # 40 ms
comes 2[56] set Delay=1                                    # 520 ms
comes 1[23] set Sync=6 tempo 120                           # an eighth, 250 ms
# the same sound each time, as Logic renders it ahead and live
same() { local d=target/check/echoeh78; mkdir -p $d; host "$@" raw $d/1 >/dev/null; host offline 1 "$@" raw $d/2 >/dev/null; cmp -s $d/1 $d/2 && [[ -s $d/1 ]] && echo "ok   the same twice" || { echo "FAIL not the same twice"; exit 1; }; }
same set Depth=.5 set Level=.8 set Feedback=.8 tone 440 .3 run .3 tone 0 0 run 2
host set Level=.6 set Blend=.3 set Feedback=.7 set Delay=.2 set Sync=3 set Depth=.4 set 'Chorus / Vibrato=1' set Outputs=1 set On=0 tone 440 .3 run .1 state
expect 'Level = 0.[5-9]*' open drag 160 88 -30 get Level
expect 'Blend = 0.[6-9]*' open drag 288 88 -30 get Blend
expect 'Feedback = 0.[7-9]*' open drag 416 88 -30 get Feedback
expect 'Delay = 0.[7-9]*' open drag 544 88 -30 get Delay
expect 'Sync = [1-9]*.0000' open drag 672 88 -30 get Sync
expect 'Depth = 0.[1-9]*' open drag 800 88 -30 get Depth
expect 'Chorus / Vibrato = 1.0000' open click 746 196 get 'Chorus / Vibrato'
expect 'Outputs = 1.0000' open click 426 196 get Outputs
expect 'Outputs = 0.0000' open click 426 196 click 406 196 get Outputs
expect 'On = 0.0000' open click 480 402 get On
host open set Level=.6 tone 440 .5 run .5 shot target/check/echoeh78.png
