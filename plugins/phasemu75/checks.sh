# What scripts/check.sh tries with this plug-in, with its functions
use Phase-Mu75 aufx:Pu75
# with both foot switches off the sound still goes through the original's parts, which leave it nearly as it is; on, what sweeps it changes it; and it ends after its input
for SUB in aufx:Pu75 aufx1:Pu75 aufx11:Pu75; do
  through '*peak 0.[23]* *' tone 440 .3 set 'Phasor A=0' set 'Phasor B=0' run 1 run .5
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run 2 run .5
done
# in a row both sides are alike; side by side, turned the other way round, they aren't
SUB=aufx11:Pu75
through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
through '*L-R 0.[0-9]*[1-9]* *' tone 440 .3 set 'Input B=0' set 'Sweep Sync=1' run .5 run 1
SUB=aufx:Pu75
host tone 440 .3 run .1 info | grep -qx 'tail 1.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set 'Depth A=.6' set 'Input B=2' set 'Sweep B=1' set 'Phasor A=0' set Pedal=.4 tone 440 .3 run .1 state
expect 'Depth A = 0.6*' open drag 100 320 30 get 'Depth A'
expect 'Feedback B = 0.[4-9]*' open drag 742 422 -30 get 'Feedback B'
expect 'Sweep Sync = 1.0000' open click 612 305 get 'Sweep Sync'
expect 'Phasor A = 0.0000' open click 330 602 get 'Phasor A'
expect 'Pedal = 0.[1-9]*' open drag 640 597 -30 get Pedal
host open tone 440 .3 shot target/check/phasemu75.png
