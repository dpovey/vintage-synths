# What scripts/check.sh tries with this plug-in, with its functions
use Drive-Pc79 aufx:Dp79
# more distortion is louder and then stays; the filter takes the edge off; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Dp79 aufx1:Dp79 aufx11:Dp79; do
  through '*peak 0.02* *' tone 440 .1 set Distortion=0 run .5 run .5
  through '*peak 0.19* *' tone 440 .1 set Distortion=1 run .5 run .5
  through '*peak 0.16* *' tone 440 .1 set Distortion=1 set Filter=1 run .5 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' set Distortion=1 tone 440 .3 run .5 tone 0 0 run 2.5 run .5
done
SUB=aufx11:Dp79; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Dp79
host tone 440 .3 run .1 info | grep -qx 'tail 3.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Distortion=.7 set Filter=.3 set Volume=.4 set On=0 tone 440 .3 run .1 state
expect 'Distortion = 0.[6-9]*' open drag 168 100 -30 get Distortion
expect 'Distortion = 0.5000' open drag 168 100 -30 twice 168 100 get Distortion
expect 'Filter = 0.[1-4]*' open drag 280 100 30 get Filter
expect 'Volume = 0.[89]*' open drag 392 100 -30 get Volume
expect 'On = 0.0000' open click 280 402 get On
# its circuit: two red LEDs are louder, in a new instance and in a project too; the mark on the pedal brings the original back
CIRCUIT=(open click 168 402 rest 1 1)
through '*peak 0.5[0-9]* *' tone 440 .1 $CIRCUIT click 1070 177 away run .5 run .5
expect 'Distortion = 0.5000' $CIRCUIT click 1070 177 get Distortion
host $CIRCUIT click 1070 177 run .1 save target/check/drivepc79.aupreset tone 440 .3 state
through '*peak 0.5[0-9]* *' load target/check/drivepc79.aupreset tone 440 .1 run .5 run .5
through '*peak 0.19* *' load target/check/drivepc79.aupreset open click 392 402 away tone 440 .1 run .5 run .5
host open tone 440 .3 shot target/check/drivepc79.png
