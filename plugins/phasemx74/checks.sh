# What scripts/check.sh tries with this plug-in, with its functions
use Phase-Mx74 aufx:Pm74
# full scale gets through; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Pm74 aufx1:Pm74 aufx11:Pm74; do
  through '*peak 0.42* *' tone 60 .3 set Speed=1 run 2 run .5
  through '*peak 0.36* *' tone 60 .3 set Speed=1 set Version=1 run 2 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run 2 run .5
done
SUB=aufx11:Pm74; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Pm74
host tone 440 .3 run .1 info | grep -qx 'tail 2.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Speed=.6 set Version=1 set On=0 tone 440 .3 run .1 state
expect 'Speed = 0.5*' open drag 230 100 -30 get Speed
expect 'Version = 1.0000' open click 240 330 get Version
expect 'Version = 0.0000' open click 240 330 click 220 330 get Version
expect 'On = 0.0000' open click 230 402 get On
host open tone 440 .3 shot target/check/phasemx74.png
