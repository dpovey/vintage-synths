# What scripts/check.sh tries with this plug-in, with its functions
use Phase-Mx75 aufx:Pm75
# full scale gets through; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Pm75 aufx1:Pm75 aufx11:Pm75; do
  through '*peak 0.34* *' tone 60 .3 set Speed=1 run 2 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run 2 run .5
done
SUB=aufx11:Pm75; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Pm75
host tone 440 .3 run .1 info | grep -qx 'tail 2.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Speed=.6 set On=0 tone 440 .3 run .1 state
expect 'Speed = 0.5*' open drag 230 100 -30 get Speed
expect 'On = 0.0000' open click 230 402 get On
host open tone 440 .3 shot target/check/phasemx75.png
