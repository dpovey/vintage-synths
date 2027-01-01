# What scripts/check.sh tries with this plug-in, with its functions
use Fuzz-Se73 aufx:Fs73
# it makes another sound of a tone; off, the tone goes through unchanged; and it ends after its input
for SUB in aufx:Fs73 aufx1:Fs73 aufx11:Fs73; do
  through '*changed 0.[0-9]*[1-9]*' set Volume=1 tone 440 .05 run .5 run 1
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' set Volume=1 tone 440 .3 run .5 tone 0 0 run 1 run .5
done
SUB=aufx11:Fs73; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Fs73
host tone 440 .3 run .1 info | grep -qx 'tail 1.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Volume=.8 set Fuzz=.4 set Scoop=.3 set Guitar=.6 set Pickup=0 set On=0 tone 440 .3 run .1 state
expect 'Volume = 0.[89]*' open drag 145 88 -30 get Volume
expect 'Volume = 0.7000' open drag 145 88 30 twice 145 88 get Volume
expect 'Fuzz = 0.[4-9]*' open drag 235 88 30 get Fuzz
expect 'Scoop = 0.[4-9]*' open drag 325 88 30 get Scoop
expect 'Guitar = 0.[4-9]*' open drag 415 88 30 get Guitar
expect 'Pickup = 0.0000' open click 360 194 get Pickup
expect 'On = 0.0000' open click 280 402 get On
host open tone 440 .3 shot target/check/fuzzse73.png
