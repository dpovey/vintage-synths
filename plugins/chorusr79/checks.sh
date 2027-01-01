# What scripts/check.sh tries with this plug-in, with its functions
use Chorus-R79 aufx:Cd79
# a steady tone comes out unsteady with every button and two of them; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Cd79 aufx1:Cd79 aufx11:Cd79; do
  for M in 1 2 4 5 8 10; do through '*changed 0.[0-9]*[1-9]*' set Mode=$M tone 440 .3 run .5 run 1; done
  through '*changed 0.0000000' tone 440 .3 run .5 set Mode=0 run .5 run .5
  through '*peak 0.0000 *' set Mode=2 tone 440 .3 run .5 tone 0 0 run 2.5 run .5
done
SUB=aufx:Cd79
through '*L-R 0.[0-9]*[1-9]*' tone 440 .3 run .5 run 1
through '*L-R 0.[0-9]*[1-9]*' set Input=1 tone 440 .3 run .5 run 1
# a mono track, with a stereo output and with a mono one: two different sides, and something
SUB=aufx1:Cd79; through '*L-R 0.[0-9]*[1-9]*' tone 440 .3 run .5 run 1
SUB=aufx11:Cd79; through '*peak 0.[1-9]*' tone 440 .3 run .5 run 1
SUB=aufx:Cd79
host tone 440 .3 run .1 info | grep -qx 'tail 2.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Mode=9 set Input=1 tone 440 .3 run .1 state
# the buttons count 1, 2, 4 and 8; a press lets the others out; OFF; and the switch beside them
expect 'Mode = 4.0000' open click 209 148 get Mode
expect 'Mode = 8.0000' open click 209 148 click 261 148 get Mode
expect 'Mode = 0.0000' open click 53 148 get Mode
expect 'Mode = 1.0000' open click 209 80 get Mode
expect 'Input = 1.0000' open click 397 148 get Input
expect 'Input = 0.0000' open click 397 148 click 345 148 get Input
host open tone 440 .3 shot target/check/chorusr79.png
