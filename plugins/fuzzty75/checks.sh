# What scripts/check.sh tries with this plug-in, with its functions
use Fuzz-Ty75 aufx:Ft75
# it makes another sound of a tone; off, the tone goes through unchanged; and it ends after its input
for SUB in aufx:Ft75 aufx1:Ft75 aufx11:Ft75; do
  through '*changed 0.[0-9]*[1-9]*' set Volume=1 tone 440 .05 run .5 run 1
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' set Volume=1 tone 440 .3 run .5 tone 0 0 run 2.5 run .5
  through '*changed 0.[0-9]*[1-9]*' set Volume=1 set Circuit=1 tone 440 .05 run .5 run 1
  through '*peak 0.0000 *' set Volume=1 set Circuit=1 tone 440 .3 run .5 tone 0 0 run 2.5 run .5
done
SUB=aufx11:Ft75; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Ft75
host tone 440 .3 run .1 info | grep -qx 'tail 3.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Volume=.8 set Boost=.4 set Guitar=.6 set Tone=.3 set Octave=0 set Circuit=1 set On=0 tone 440 .3 run .1 state
expect 'Volume = 0.[89]*' open drag 145 88 -30 get Volume
expect 'Volume = 0.7000' open drag 145 88 30 twice 145 88 get Volume
expect 'Boost = 0.[3-9]*' open drag 235 88 -30 get Boost
expect 'Guitar = 0.[4-9]*' open drag 325 88 30 get Guitar
expect 'Tone = 0.[4-9]*' open drag 415 88 30 get Tone
expect 'Octave = 0.0000' open click 190 402 get Octave
expect 'Circuit = 1.0000' open click 380 194 get Circuit
expect 'On = 0.0000' open click 370 402 get On
# a project from before the switch has the circuit that there was, also where the other one played until then
old=(load plugins/fuzzty75/before-older.aupreset)
expect 'Circuit = 0.0000' $old get Circuit
expect 'Circuit = 0.0000' set Circuit=1 run .1 $old run .1 get Circuit
expect 'Boost = 0.4000' $old get Boost
host open tone 440 .3 shot target/check/fuzzty75.png
