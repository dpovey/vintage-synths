# What scripts/check.sh tries with this plug-in, with its functions
use Flange-Eh78 aufx:Fl78
# a steady tone comes out unsteady while it sweeps, and steady at FILTER MATRIX; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Fl78 aufx1:Fl78 aufx11:Fl78; do
  through '*changed 0.[0-9]*[1-9]*' tone 440 .3 run .5 run 1
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' set Color=1 tone 440 .3 run .5 tone 0 0 run 2.5 run .5
done
SUB=aufx11:Fl78; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Fl78
host tone 440 .3 run .1 info | grep -qx 'tail 3.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Rate=.7 set Range=.3 set Color=.4 set Mode=1 set On=0 tone 440 .3 run .1 state
expect 'Color = 0.[7-9]*' open drag 168 88 -30 get Color
expect 'Color = 0.6000' open drag 168 88 -30 twice 168 88 get Color
expect 'Range = 0.[4-7]*' open drag 280 88 30 get Range
expect 'Rate = 0.[5-9]*' open drag 392 88 -30 get Rate
expect 'Mode = 1.0000' open click 290 194 get Mode
expect 'Mode = 0.0000' open click 290 194 click 270 194 get Mode
expect 'On = 0.0000' open click 280 402 get On
host open tone 440 .3 shot target/check/flangeeh78.png
