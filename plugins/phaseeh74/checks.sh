# What scripts/check.sh tries with this plug-in, with its functions
use Phase-Eh74 aufx:Pe74
# full scale gets through; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Pe74 aufx1:Pe74 aufx11:Pe74; do
  through '*peak 0.* *' tone 60 .3 set Rate=1 run 2 run .5
  through '*peak 0.* *' tone 60 .3 set Rate=1 set Color=1 run 2 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 set Color=1 run .5 tone 0 0 run 2 run .5
done
SUB=aufx11:Pe74; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Pe74
host tone 440 .3 run .1 info | grep -qx 'tail 2.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Rate=.6 set Color=1 set On=0 tone 440 .3 run .1 state
expect 'Rate = 0.5*' open drag 230 100 -30 get Rate
expect 'Color = 1.0000' open click 240 330 get Color
expect 'On = 0.0000' open click 230 402 get On
host open tone 440 .3 shot target/check/phaseeh74.png
