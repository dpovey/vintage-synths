# What scripts/check.sh tries with this plug-in, with its functions
use Phase-Se68 aufx:Ps68
# it pulses, also with one side as on the original; a tone in the middle stays there; and it ends after its input
for SUB in aufx:Ps68 aufx1:Ps68 aufx11:Ps68; do
  through '*changed 0.[1-9]*' tone 440 .3 run .5 run 1
  through '*peak 0.0000 *' set Intensity=1 set Speed=1 tone 440 .3 run .5 tone 0 0 run 1.2 run .5
done
SUB=aufx11:Ps68; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Ps68
host tone 440 .3 run .1 info | grep -qx 'tail 6.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Speed=.5 set Intensity=.4 set Mode=1 set Cancel=1 tone 440 .3 run .1 state
expect 'Mode = 1.0000' open click 218 146 get Mode
expect 'Mode = 0.0000' open click 218 146 click 198 146 get Mode
expect 'Cancel = 1.0000' open click 704 369 get Cancel
expect 'Volume = 0.[89]*' open drag 88 146 -30 get Volume
expect 'Intensity = 0.[89]*' open drag 344 146 -30 get Intensity
expect 'Intensity = 0.7000' open drag 344 146 -30 twice 344 146 get Intensity
expect 'Speed = 0.[6-9]*' open drag 664 196 -60 get Speed
host open tone 440 .3 shot target/check/phasese68.png
