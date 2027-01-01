# What scripts/check.sh tries with this plug-in, with its functions
use Comp-Ad72 aufx:Ca72
# at 1:1 a tone stays as loud as it is, at 2:1 and with the limiter only a loud one is turned down; the gate shuts out a soft one; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Ca72 aufx1:Ca72 aufx11:Ca72; do
  through '*peak 0.38* *' tone 440 .3 set Ratio=0 run 1 run .5
  through '*peak 0.039* *' tone 440 .03 run 1 run .5
  through '*peak 0.17* *' tone 440 .3 run 1 run .5
  through '*peak 0.26* *' tone 440 .3 set Ratio=0 set 'Peak Limit=1' run 1 run .5
  through '*peak 0.001* *' tone 440 .01 set Ratio=0 set Expander=2 run 1 run .5
  through '*peak 0.13* *' tone 440 .1 set Ratio=0 set Expander=2 run 1 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run 1.5 run .5
done
SUB=aufx11:Ca72; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Ca72
host tone 440 .3 run .1 info | grep -qx 'tail 30.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
# the same to the last bit each time; the engine's own tests try blocks of other lengths
d=target/check/compad72-twice; mkdir -p $d
for n in 1 2; do host set 'Peak Limit=1' set Expander=0 feed demo/talke77-voice.wav run 2 raw $d/$n > /dev/null; done
[[ -s $d/1 ]] && cmp $d/1 $d/2 && echo "ok   the same each time" || { echo "FAIL it sounds different the second time"; exit 1; }
host set Input=.5 set Ratio=4 set Threshold=8 set Attack=2 set Release=8 set 'Peak Limit=1' set Expander=0 set 'Expander Threshold=.2' set Range=.4 set 'Stereo Coupling=1' set On=0 tone 440 .3 run .1 state
expect 'Input = 0.[4-9]*' open drag 95 68 -30 get Input
expect 'Input = 0.3500' open drag 95 68 -30 twice 95 68 get Input
expect 'Output = [01].*' open drag 95 236 30 get Output
expect 'Ratio = 2.0000' open drag 485 236 -30 get Ratio
expect 'Threshold = [67].0000' open drag 350 236 -30 get Threshold
expect 'Release = 4.0000' open drag 215 236 -30 get Release
expect 'Attack = 2.0000' open click 188 170 get Attack
expect 'Attack = 0.0000' open click 188 132 get Attack
expect 'Peak Limit = 1.0000' open click 293 166 get 'Peak Limit'
expect 'Expander = 0.0000' open click 393 132 get Expander
expect 'Expander = 2.0000' open click 393 172 get Expander
expect 'Expander Attack = 2.0000' open click 495 172 get 'Expander Attack'
expect 'Expander Threshold = 0.[1-4]*' open drag 350 68 30 get 'Expander Threshold'
expect 'Expander Release = 0.[6-9]*' open drag 215 68 -30 get 'Expander Release'
expect 'Range = 0.[5-9]*' open drag 485 68 30 get Range
expect 'Stereo Coupling = 0.0000' open click 800 215 get 'Stereo Coupling'
expect 'On = 0.0000' open click 85 152 get On
host open tone 440 .3 shot target/check/compad72.png
