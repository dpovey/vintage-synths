# What scripts/check.sh tries with this plug-in, with its functions
use Eq-Pu61 aufx:Ep61
# with its knobs at 0 a tone comes out as loud as it went in; BOOST and ATTEN do theirs, and only on their side; the key takes both away; and it ends after its input
for SUB in aufx:Ep61 aufx1:Ep61 aufx11:Ep61; do
  through '*peak 0.(0999|1000) *' tone 1000 .1 run .5 run .5
  through '*peak 0.49?? *' tone 60 .1 set 'Low Boost=1' run .5 run .5
  through '*peak 0.013? *' tone 60 .1 set 'Low Atten=1' run .5 run .5
  through '*peak 0.8[23]?? *' tone 8000 .1 set 'High Boost=1' set Bandwidth=0 run .5 run .5
  through '*peak 0.009? *' tone 10000 .1 set 'High Atten=1' set 'Atten Select=0' run .5 run .5
  through '*peak 0.(0999|1000) *' tone 1000 .1 set 'High Boost=1' set 'Low Atten=1' set EQ=1 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 set Drive=1 run .5 tone 0 0 run 1.5 run .5
done
SUB=aufx11:Ep61; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Ep61
host tone 440 .3 run .1 info | grep -qx 'tail 1.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set EQ=1 set 'Low Frequency=3' set 'Low Boost=.5' set 'Low Atten=.4' set 'High Frequency=6' set Bandwidth=.1 set 'High Boost=.3' set 'Atten Select=2' set 'High Atten=.2' set Drive=.7 set Level=.4 tone 440 .3 run .1 state
# the same to the last bit each time, and for a bounce, also while knobs move
d=target/check/$j; mkdir -p $d
plays() { host $1 $2 tone 220 .3 run .2 set 'Low Boost=.7' run .3 set 'High Frequency=0' set 'High Boost=.6' run .3 raw $d/$3 > /dev/null; }
plays offline 0 one; plays offline 0 two; plays offline 1 bounce
cmp -s $d/one $d/two && cmp -s $d/one $d/bounce && [[ -s $d/one ]] && echo "ok   the same each time" || { echo "FAIL it differs from one time to the next"; exit 1; }
expect 'Low Boost = 0.[1-9]*' open drag 282 82 -30 get 'Low Boost'
expect 'Low Atten = 0.[1-9]*' open drag 404 82 -30 get 'Low Atten'
expect 'High Boost = 0.[1-9]*' open drag 564 82 -30 get 'High Boost'
expect 'High Atten = 0.[1-9]*' open drag 682 82 -30 get 'High Atten'
expect 'Bandwidth = 0.[6-9]*' open drag 484 204 -30 get Bandwidth
expect 'Bandwidth = 0.5000' open drag 484 204 -30 twice 484 204 get Bandwidth
expect 'EQ = 1.0000' open click 218 224 get EQ
expect 'EQ = 0.0000' open click 218 224 click 218 184 get EQ
expect 'Low Frequency = 0.0000' open click 306 206 get 'Low Frequency'
expect 'Low Frequency = 3.0000' open click 378 206 get 'Low Frequency'
expect 'High Frequency = 0.0000' open click 588 206 get 'High Frequency'
expect 'High Frequency = 6.0000' open click 660 206 get 'High Frequency'
expect 'Atten Select = 2.0000' open click 846 74 get 'Atten Select'
expect 'Drive = 0.[6-9]*' open drag 770 222 -30 get Drive
expect 'Level = 0.[1-4]*' open drag 852 222 30 get Level
host open tone 440 .3 shot target/check/eqpu61.png
