# What scripts/check.sh tries with this plug-in, with its functions
use Flange-An79 aufx:Fa79
# a tone comes out unsteady while it sweeps; full scale gets through at both places of the switch with ENHANCE up; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Fa79 aufx1:Fa79 aufx11:Fa79; do
  through '*changed 0.[0-9]*[1-9]*' tone 440 .3 run .5 run 1
  for H in 0 1; do through '*peak [0-2].[0-9]*[1-9]* *' tone 60 .9 set Harmonics=$H set Enhance=1 run 1 run .5; done
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' set Enhance=1 tone 440 .3 run .5 tone 0 0 run 6 run .5
done
SUB=aufx11:Fa79; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Fa79
host tone 440 .3 run .1 info | grep -qx 'tail 6.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
# THRESHOLD down takes the delayed sound away from a soft tone: what is left no longer sweeps
through '*peak 0.0020 *' set Threshold=0 set Enhance=0 tone 440 .003 run 2 run 1
# a foot pedal over MIDI moves MANUAL, as the original's socket does
expect 'Manual = 0.5039' open midi B0 0B 40 run .1 click 30 450 click 30 450 get Manual
host set Threshold=.7 set Manual=.3 set Range=.4 set Speed=.6 set Enhance=.8 set Harmonics=1 set On=0 tone 440 .3 run .1 state
expect 'Harmonics = 1.0000' open click 164 66 get Harmonics
expect 'Harmonics = 0.0000' open click 164 66 click 146 66 get Harmonics
expect 'Threshold = 0.[4-9]*' open drag 156 137 50 get Threshold
expect 'Manual = 0.[6-9]*' open drag 268 137 -30 get Manual
expect 'Manual = 0.5000' open drag 268 137 30 twice 268 137 get Manual
expect 'Range = 0.[4-9]*' open drag 364 136 50 get Range
expect 'Speed = 0.[3-9]*' open drag 464 136 -30 get Speed
expect 'Enhance = 0.[6-9]*' open drag 564 136 -30 get Enhance
expect 'On = 0.0000' open click 350 402 get On
host open tone 440 .3 shot target/check/flangean79.png
