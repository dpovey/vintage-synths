# What scripts/check.sh tries with this plug-in, with its functions
use Fuzz-If75 aufx:Fi75
# it makes another sound of a tone; off, the tone goes through unchanged; and it ends after its input, with both sets of values
for SUB in aufx:Fi75 aufx1:Fi75 aufx11:Fi75; do
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  for values in 0 1; do
    through '*changed 0.[0-9]*[1-9]*' set Values=$values tone 440 .05 run .5 run 1
    through '*peak 0.0000 *' set Values=$values tone 440 .3 run .5 tone 0 0 run 5.5 run .5
  done
done
SUB=aufx11:Fi75; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Fi75
host tone 440 .3 run .1 info | grep -qx 'tail 6.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Harmonics=.4 set Balance=.8 set Diodes=0 set Pickup=0 set Values=1 set On=0 tone 440 .3 run .1 state
expect 'Harmonics = 0.[6-9]*' open drag 190 88 30 get Harmonics
expect 'Harmonics = 1.0000' open drag 190 88 30 twice 190 88 get Harmonics
expect 'Balance = 0.[89]*' open drag 370 88 -30 get Balance
expect 'Values = 1.0000' open click 216 194 get Values
expect 'Pickup = 0.0000' open click 350 194 get Pickup
expect 'Diodes = 0.0000' open click 190 402 get Diodes
expect 'On = 0.0000' open click 370 402 get On
host open tone 440 .3 shot target/check/fuzzif75.png
