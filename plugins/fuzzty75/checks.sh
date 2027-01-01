# What scripts/check.sh tries with this plug-in, with its functions
use Fuzz-Ty75 aufx:Ft75
# it makes another sound of a tone; off, the tone goes through unchanged; and it ends after its input
for SUB in aufx:Ft75 aufx1:Ft75 aufx11:Ft75; do
  through '*changed 0.[0-9]*[1-9]*' set Volume=1 tone 440 .05 run .5 run 1
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' set Volume=1 tone 440 .3 run .5 tone 0 0 run 2.5 run .5
done
SUB=aufx11:Ft75; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Ft75
host tone 440 .3 run .1 info | grep -qx 'tail 3.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Volume=.8 set Boost=.4 set Guitar=.6 set Tone=.3 set Octave=0 set On=0 tone 440 .3 run .1 state
expect 'Volume = 0.[89]*' open drag 190 88 -30 get Volume
expect 'Volume = 0.7000' open drag 190 88 30 twice 190 88 get Volume
expect 'Boost = 0.[3-9]*' open drag 370 88 -30 get Boost
expect 'Guitar = 0.[4-9]*' open drag 190 214 30 get Guitar
expect 'Tone = 0.[4-9]*' open drag 370 214 30 get Tone
expect 'Octave = 0.0000' open click 168 402 get Octave
expect 'On = 0.0000' open click 280 402 get On
host open tone 440 .3 shot target/check/fuzzty75.png
