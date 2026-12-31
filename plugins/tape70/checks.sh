# What scripts/check.sh tries with this plug-in, with its functions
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
