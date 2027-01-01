# What scripts/check.sh tries with this plug-in, with its functions
use Phase-Mx76 aufx:Pm76
# full scale gets through in every place of the switch; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Pm76 aufx1:Pm76 aufx11:Pm76; do
  for I in 0 1 2 3; do through '*peak [01].[0-9]*[1-9]* *' tone 60 .3 set Speed=1 set Intensity=$I run 2 run .5; done
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 set Intensity=1 run .5 tone 0 0 run 2 run .5
done
SUB=aufx11:Pm76; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Pm76
host tone 440 .3 run .1 info | grep -qx 'tail 2.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Speed=.6 set Intensity=3 set On=0 tone 440 .3 run .1 state
expect 'Speed = 0.[56]*' open drag 155 106 -50 get Speed
expect 'Intensity = [123].0000' open drag 305 106 -50 get Intensity
expect 'On = 0.0000' open click 230 402 get On
host open tone 440 .3 shot target/check/phasemx76.png
