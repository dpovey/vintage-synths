# What scripts/check.sh tries with this plug-in, with its functions
use Chorus-Bo85 aufx:Cb85
# a steady tone comes out unsteady in every mode, and different at the two sides; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Cb85 aufx1:Cb85 aufx11:Cb85; do
  for M in 0 1 2 3; do through '*changed 0.[0-9]*[1-9]*' set Mode=$M tone 440 .3 run .5 run 1; done
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' set Mode=1 tone 440 .3 run .5 tone 0 0 run 2.5 run .5
done
SUB=aufx:Cb85
through '*L-R 0.[0-9]*[1-9]*' tone 440 .3 run .5 run 1
through '*L-R 0.0000 *' set Output=1 tone 440 .3 run .5 run 1
host tone 440 .3 run .1 info | grep -qx 'tail 2.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Mode=1 set Output=1 set On=0 tone 440 .3 run .1 state
expect 'Mode = 3.0000' open click 388 92 get Mode
expect 'Mode = 0.0000' open click 388 92 click 172 92 get Mode
expect 'Mode = 1.0000' open click 244 92 get Mode
expect 'Output = 1.0000' open click 290 176 get Output
expect 'On = 0.0000' open click 280 402 get On
host open tone 440 .3 shot target/check/chorusbo85.png
