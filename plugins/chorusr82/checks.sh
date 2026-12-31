# What scripts/check.sh tries with this plug-in, with its functions
use Chorus-R82 aufx:Ch82
# what goes in comes out unchanged when it is off, also after it was on; on, a sine becomes wide without getting louder
for SUB in aufx:Ch82 aufx1:Ch82 aufx11:Ch82; do
  through '*changed 0.0000000' tone 440 .3 run .5 set Chorus=0 run .5 run .5
  through '*changed 0.[1-9]*' tone 440 .3 run .5 run 1
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run .5 run .5
done
SUB=aufx1:Ch82; through '*L-R 0.[1-9]*' tone 440 .3 run .5 run 1
SUB=aufx11:Ch82; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Ch82
host tone 440 .3 run .1 info | grep -qx 'tail 0.060 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Chorus=3 set Mix=0.3 tone 440 .3 run .1 state
# the buttons: I is on; II joins it; I goes; OFF; between their row and the title there is nothing to push
expect 'Chorus = 3.0000' open click 183 148 get Chorus
expect 'Chorus = 2.0000' open click 183 148 click 131 148 get Chorus
expect 'Chorus = 0.0000' open click 79 148 get Chorus
expect 'Chorus = 1.0000' open click 183 80 get Chorus
expect 'Mix = 0.7*' open drag 315 123 -36 get Mix
expect 'Mix = 0.5652' open drag 315 123 -36 twice 315 123 get Mix
# nothing here can be bound, played or opened: right-clicks and clicks beside the controls do nothing
expect 'Mix = 0.5652' open rclick 315 123 click 200 24 click 390 100 get Mix
host open tone 440 .3 shot target/check/chorusr82.png
