# What scripts/check.sh tries with this plug-in, with its functions
use Fuzz-Da66 aufx:Fd66
# the fuzz makes a louder tone than the soft one that goes in; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Fd66 aufx1:Fd66 aufx11:Fd66; do
  through '*changed 0.[0-9]*[1-9]*' set Volume=1 tone 440 .05 run .5 run 1
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' set Volume=1 tone 440 .3 run .5 tone 0 0 run 2.5 run .5
done
SUB=aufx11:Fd66; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Fd66
host tone 440 .3 run .1 info | grep -qx 'tail 3.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Volume=.8 set Fuzz=.4 set Guitar=.6 set Pickup=0 set Circuit=3 set On=0 tone 440 .3 run .1 state
expect 'Volume = 0.[89]*' open drag 168 88 -30 get Volume
expect 'Volume = 0.7000' open drag 168 88 30 twice 168 88 get Volume
expect 'Fuzz = 0.[4-9]*' open drag 280 88 30 get Fuzz
expect 'Guitar = 0.[4-9]*' open drag 392 88 30 get Guitar
expect 'Pickup = 0.0000' open click 360 194 get Pickup
expect 'Circuit = [1-3].0000' open drag 168 386 -60 get Circuit
expect 'On = 0.0000' open click 280 402 get On
host open tone 440 .3 shot target/check/fuzzda66.png
