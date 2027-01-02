# What scripts/check.sh tries with this plug-in, with its functions
use Comp-Ur70 aufx:Cu70
# a soft tone gets through as loud as with ATTACK at OFF, a loud one is turned down, by less at 20:1 than at 4:1, as on the original; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Cu70 aufx1:Cu70 aufx11:Cu70; do
  through '*peak 0.05* *' tone 440 .03 run 1 run .5
  through '*peak 0.05* *' tone 440 .03 set Attack=0 run .5 run .5
  through '*peak 0.16* *' tone 440 .3 run 1 run .5
  through '*peak 0.24* *' tone 440 .3 set Ratio=3 run 1 run .5
  through '*peak 0.1[89]* *' tone 440 .3 set Ratio=4 run 1 run .5
  through '*peak 0.54* *' tone 440 .3 set Attack=0 run .5 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run 1.5 run .5
done
SUB=aufx11:Cu70; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Cu70
host tone 440 .3 run .1 info | grep -qx 'tail 10.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
# the same to the last bit each time; the engine's own tests try blocks of other lengths
d=target/check/compur70-twice; mkdir -p $d
for n in 1 2; do host set Ratio=4 set Attack=.8 set Release=1 feed demo/talke77-voice.wav run 2 raw $d/$n > /dev/null; done
[[ -s $d/1 ]] && cmp $d/1 $d/2 && echo "ok   the same each time" || { echo "FAIL it sounds different the second time"; exit 1; }
host set Input=.6 set Output=.4 set Attack=.8 set Release=.2 set Ratio=4 set Meter=2 set Link=0 set On=0 tone 440 .3 run .1 state
expect 'Input = 0.[6-9]*' open drag 118 106 -30 get Input
expect 'Input = 0.5000' open drag 118 106 -30 twice 118 106 get Input
expect 'Output = 0.[45]*' open drag 268 106 30 get Output
expect 'Attack = 0.[6-9]*' open drag 385 66 -30 get Attack
expect 'Release = 0.[4-6]*' open drag 385 162 30 get Release
expect 'Ratio = 3.0000' open click 490 57 get Ratio
expect 'Ratio = 2.0000' open click 490 87 get Ratio
expect 'Ratio = 1.0000' open click 490 117 get Ratio
expect 'Ratio = 4.0000' open click 490 177 get Ratio
expect 'Ratio = 0.0000' open click 490 177 click 490 147 get Ratio
expect 'Meter = 1.0000' open click 818 87 get Meter
expect 'Meter = 2.0000' open click 818 117 get Meter
expect 'Meter = 0.0000' open click 818 117 click 818 57 get Meter
expect 'On = 0.0000' open click 818 147 get On
expect 'Link = 0.0000' open click 874 60 get Link
host open tone 440 .3 shot target/check/compur70.png
