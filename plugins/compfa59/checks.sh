# What scripts/check.sh tries with this plug-in, with its functions
use Comp-Fa59 aufx:Cf59
# a soft tone gets through and INPUT GAIN lifts it by what it says; a loud one is turned down, unless THRESHOLD is at 0; GANG gives both sides the upper row's knobs; LAT-VERT hears a tone in the middle 3 dB
# louder; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Cf59 aufx1:Cf59 aufx11:Cf59; do
  through '*peak 0.012* *' tone 440 .01 run 1 run .5
  through '*peak 0.024* *' tone 440 .01 set 'Input Gain=.8' run 1 run .5
  through '*peak 0.048* *' tone 440 .01 set Output=.8 run 1 run .5
  through '*peak 0.1[78]* *' tone 440 .5 run 1 run .5
  through '*peak 0.61* *' tone 440 .5 set Threshold=0 run 1 run .5
  through '*peak 0.1[78]* *' tone 440 .5 set 'Threshold 2=0' run 1 run .5
  through '*peak 0.1[23]* *' tone 440 .5 set Mode=1 run 1 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run 1.5 run .5
done
SUB=aufx:Cf59
through '*L-R 0.43* *' tone 440 .5 set Gang=0 set 'Threshold 2=0' run 1 run .5
host tone 440 .3 run .1 info | grep -qx 'tail 45.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
# the same to the last bit each time; the engine's own tests try blocks of other lengths
d=target/check/compfa59-twice; mkdir -p $d
for n in 1 2; do host set 'Input Gain=.8' set Threshold=1 feed demo/talke77-voice.wav run 2 raw $d/$n > /dev/null; done
[[ -s $d/1 ]] && cmp $d/1 $d/2 && echo "ok   the same each time" || { echo "FAIL it sounds different the second time"; exit 1; }
host set 'Input Gain=.6' set 'Input Gain 2=.4' set Threshold=.8 set 'Threshold 2=.3' set 'Time Constant=2' set 'Time Constant 2=4' set 'DC Threshold=.2' set 'DC Threshold 2=.9' set Mode=1 set Gang=0 set Output=.7 set On=0 tone 440 .3 run .1 state
expect 'Input Gain = 0.6*' open drag 470 128 -30 get 'Input Gain'
expect 'Input Gain = 0.5000' open drag 470 128 -30 twice 470 128 get 'Input Gain'
expect 'Input Gain 2 = 0.3*' open drag 470 310 30 get 'Input Gain 2'
expect 'Threshold = 0.[5-8]*' open drag 615 128 30 get Threshold
expect 'Threshold 2 = 0.[5-8]*' open drag 615 310 30 get 'Threshold 2'
expect 'DC Threshold = 0.[7-9]*' open drag 345 128 -30 get 'DC Threshold'
expect 'DC Threshold 2 = 0.[7-9]*' open drag 345 310 -30 get 'DC Threshold 2'
expect 'Output = 0.6*' open drag 868 310 -30 get Output
expect 'Time Constant = 5.0000' open click 778 126 get 'Time Constant'
expect 'Time Constant = 2.0000' open click 741 99 get 'Time Constant'
expect 'Time Constant 2 = 5.0000' open click 778 320 get 'Time Constant 2'
expect 'Mode = 1.0000' open click 782 196 get Mode
expect 'Mode = 0.0000' open click 782 196 click 718 196 get Mode
expect 'Gang = 0.0000' open click 868 108 get Gang
expect 'On = 0.0000' open click 62 138 get On
host open tone 440 .15 run 1 shot target/check/compfa59.png
