# What scripts/check.sh tries with this plug-in, with its functions
use Filter-Mu72 aufx:Fu72
# a loud sound opens the filter and a soft one leaves it shut, and DOWN does the opposite: a tone far above where the filter rests comes through LP only while it is open
for SUB in aufx:Fu72 aufx1:Fu72 aufx11:Fu72; do
  through '*peak 0.0[01]* *' tone 3000 .05 set Mode=0 set Gain=0 run .5 run .5
  through '*peak 0.[1-9]* *' tone 3000 .05 set Mode=0 set Gain=0.8 run .5 run .5
  through '*peak 0.0[0-6]* *' tone 3000 .05 set Mode=0 set Gain=0.8 set Drive=0 run .5 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run 1 run 1
done
SUB=aufx11:Fu72; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Fu72
host tone 440 .3 run .1 info | grep -qx 'tail 2.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Gain=.7 set Peak=.3 set Mode=1 set Range=1 set Drive=0 set On=0 set Sweep=.6 set Level=.4 tone 440 .3 run .1 state
expect 'Gain = 0.[6-9]*' open drag 218 280 -30 get Gain
expect 'Peak = 0.[5-9]*' open drag 218 188 -30 get Peak
expect 'On = 0.0000' open click 280 466 get On
expect 'Sweep = 0.[3-9]*' open drag 210 616 -30 get Sweep
expect 'Level = 0.[1-5]*' open drag 350 616 30 get Level
host open tone 440 .3 shot target/check/filtermu72.png
