# What scripts/check.sh tries with this plug-in, with its functions
use Chorus-Bo79 aufx:Cb79
# a steady tone comes out unsteady; off, the dry sound goes through steadily and a third of a decibel softer; and nothing after the tail
for SUB in aufx:Cb79 aufx1:Cb79 aufx11:Cb79; do
  through '*changed 0.[0-9]*[1-9]*' set Depth=1 tone 440 .3 run .5 run 1
  through '*peak 0.19[23]* *' set On=0 tone 440 .2 run .5 run .5
  through '*peak 0.0000 *' set Depth=1 tone 440 .3 run .5 tone 0 0 run 1.5 run .5
done
SUB=aufx:Cb79
through '*L-R 0.0000 *' set Depth=1 tone 440 .3 run .5 run 1
host tone 440 .3 run .1 info | grep -qx 'tail 1.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
# DEPTH is heard: with a slow sweep, the loudest and the softest tenth of a second of a tone lie far apart with it up, and close together with it down
range() { local a=() i; for ((i = 0; i < 20; i++)); do a+=(run .1); done
  host "$@" tone 1000 .3 run .2 $a | sed -n 's/^run 0.1.*peak \([^ ]*\).*/\1/p' | awk 'NR == 1 {a = b = $1} {if ($1 < a) a = $1; if ($1 > b) b = $1} END {printf "%.3f", b - a}'; }
DOWN=$(range set Depth=0 set Rate=0) UP=$(range set Depth=1 set Rate=0)
(( UP > DOWN + .1 )) && echo "ok   DEPTH: $DOWN to $UP" || { echo "FAIL DEPTH: $DOWN to $UP"; exit 1; }
# and RATE: with a fast one every tenth of a second holds most of a sweep, so they are alike
FAST=$(range set Depth=1 set Rate=1)
(( FAST < UP / 2 )) && echo "ok   RATE: $FAST when fast" || { echo "FAIL RATE: $FAST when fast"; exit 1; }
# the same sound each time, as Logic renders it ahead and live
same() { local d=target/check/chorusbo79; mkdir -p $d; host "$@" raw $d/1 >/dev/null; host offline 1 "$@" raw $d/2 >/dev/null; cmp -s $d/1 $d/2 && [[ -s $d/1 ]] && echo "ok   the same twice" || { echo "FAIL not the same twice"; exit 1; }; }
same set Rate=.8 set Depth=.8 tone 440 .3 run .3 tone 0 0 run 2
host set Rate=.7 set Depth=.3 set On=0 tone 440 .3 run .1 state
expect 'Rate = 0.[6-9]*' open drag 196 88 -30 get Rate
expect 'Depth = 0.[6-9]*' open drag 364 88 -30 get Depth
expect 'On = 0.0000' open click 280 402 get On
host open tone 440 .3 run .5 shot target/check/chorusbo79.png
