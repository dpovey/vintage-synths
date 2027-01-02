# What scripts/check.sh tries with this plug-in, with its functions
use Filter-Sy75 aufx:Sy75
# FREQUENCY decides which tone is loud; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Sy75 aufx1:Sy75 aufx11:Sy75; do
  through '*peak 0.[2-9]* *' set Bandwidth=1 set Frequency=0 tone 110 .1 run 1 run .5
  through '*peak 0.0[01]* *' set Bandwidth=1 set Frequency=1 tone 110 .1 run 1 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run 2.5 run .5
done
SUB=aufx11:Sy75; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Sy75
host tone 440 .3 run .1 info | grep -qx 'tail 3.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Frequency=.4 set Bandwidth=.8 set Gain=.2 set Volume=.6 set On=0 tone 440 .3 run .1 state
expect 'Frequency = 0.[6-9]*' open drag 144 108 -30 get Frequency
expect 'Frequency = 0.5000' open drag 144 108 -30 twice 144 108 get Frequency
expect 'Bandwidth = 0.[6-9]*' open drag 235 108 -30 get Bandwidth
expect 'Gain = 0.[1-4]*' open drag 325 108 30 get Gain
expect 'Volume = 0.[89]*' open drag 416 108 -30 get Volume
expect 'On = 0.0000' open click 280 402 get On
host open tone 440 .3 shot target/check/filtersy75.png
