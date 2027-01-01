# What scripts/check.sh tries with this plug-in, with its functions
use Plate-Et57 aufx:Pe57
# nothing of it: the sound goes through unchanged. Only it: as loud as what goes in, about, and both sides differ, also on a mono track; and its tail ends
for SUB in aufx:Pe57 aufx1:Pe57; do
  through '*changed 0.0000000' set Mix=0 tone 440 .3 run .5 run .5
  through '*peak 0.[1-5]* L-R 0.[1-9]*' set Mix=1 tone 440 .3 run 2 run 1
  through '*peak 0.0000 *' set Mix=1 tone 440 .3 run .5 tone 0 0 run 13 run 1
done
SUB=aufx11:Pe57; through '*L-R 0.0000 *' set Mix=1 tone 440 .3 run .5 run 1
SUB=aufx:Pe57
# the host is told how long it rings at this setting, and is told anew when that changes
rings() { local s=$1; shift; host "$@" run .1 info | grep -qx "tail $s s" && echo "ok   tail $s s" || { echo "FAIL tail $s s: $*"; exit 1; }; }
rings 2.900; rings 31.906 set Decay=1; rings 1.930 set Decay=1 run .1 set Decay=.1; rings 32.258 set Decay=1 set Plate=1 set 'Pre-Delay=1'
tail_told 2.900 31.906 Decay=1
host set Decay=.6 set 'Pre-Delay=.4' set 'Bass Cut=2' set Plate=1 set Mix=.5 tone 440 .3 run .1 state
# the same to the last bit each time, and for a bounce, also with the damper moving
d=target/check/$j; mkdir -p $d
plays() { host $1 $2 set Mix=1 tone 220 .3 run .2 set Decay=.9 run .2 set Decay=0 run .5 raw $d/$3 > /dev/null; }
plays offline 0 one; plays offline 0 two; plays offline 1 bounce
cmp -s $d/one $d/two && cmp -s $d/one $d/bounce && [[ -s $d/one ]] && echo "ok   the same each time" || { echo "FAIL it differs from one time to the next"; exit 1; }
expect 'Decay = 0.[4-9]*' open drag 315 146 -30 get Decay
expect 'Decay = 0.3243' open drag 315 146 -30 twice 315 146 get Decay
expect 'Bass Cut = 3.0000' open click 391 290 get 'Bass Cut'
expect 'Bass Cut = 0.0000' open click 391 290 click 253 290 get 'Bass Cut'
expect 'Plate = 1.0000' open click 548 290 get Plate
expect 'Mix = 0.[3-9]*' open drag 567 124 -30 get Mix
host open tone 440 .3 shot target/check/plateet57.png
