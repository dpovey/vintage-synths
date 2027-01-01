# What scripts/check.sh tries with this plug-in, with its functions
use Comp-Te62 aufx:Ct62
# it turns a loud tone down by more than a soft one, and with the knob at 0 neither; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Ct62 aufx1:Ct62 aufx11:Ct62; do
  through '*peak 0.07* *' tone 440 .03 set 'Peak Reduction=0' run .5 run .5
  through '*peak 0.73* *' tone 440 .3 set 'Peak Reduction=0' run .5 run .5
  through '*peak 0.03* *' tone 440 .03 set 'Peak Reduction=.5' run 1 run .5
  through '*peak 0.07* *' tone 440 .3 set 'Peak Reduction=.5' run 1 run .5
  through '*peak 0.03* *' tone 440 .3 set 'Peak Reduction=.5' set Mode=1 run 1 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run 1.5 run .5
done
SUB=aufx11:Ct62; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Ct62
host tone 440 .3 run .1 info | grep -qx 'tail 20.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set 'Peak Reduction=.7' set Gain=.3 set Mode=1 set Emphasis=.4 set Link=0 set Meter=2 set On=0 tone 440 .3 run .1 state
expect 'Gain = 0.[3-9]*' open drag 245 112 -30 get Gain
expect 'Gain = 0.2500' open drag 245 112 -30 twice 245 112 get Gain
expect 'Peak Reduction = 0.[3-9]*' open drag 695 112 -30 get 'Peak Reduction'
expect 'Mode = 1.0000' open click 92 90 get Mode
expect 'Mode = 0.0000' open click 92 90 click 92 60 get Mode
expect 'Link = 0.0000' open click 816 168 get Link
expect 'Meter = 2.0000' open click 868 60 get Meter
expect 'On = 0.0000' open click 874 190 get On
expect 'Emphasis = 0.[1-9]*' open drag 92 192 -30 get Emphasis
host open tone 440 .3 shot target/check/compte62.png
