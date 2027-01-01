# What scripts/check.sh tries with this plug-in, with its functions
use Rotor-Le63 aufx:Ro63
# two microphones make two sides, also of a mono track; on a track that stays mono both are one; and it ends after its input
for SUB in aufx:Ro63 aufx1:Ro63; do
  through '*peak 0.[1-9]* L-R 0.[0-9]*[1-9]*' tone 440 .3 run 2 run 1
  through '*peak 0.0000 *' tone 440 .3 set Drive=1 run .5 tone 0 0 run 2 run 1
done
SUB=aufx11:Ro63; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Ro63
host tone 440 .3 run .1 info | grep -qx 'tail 1.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Speed=2 set Drive=.9 set 'Mic Distance=.2' set 'Mic Width=1' set Balance=.7 set Level=-6 tone 440 .3 run .1 state
# the same to the last bit each time, and for a bounce, also while it speeds up
d=target/check/$j; mkdir -p $d
plays() { host $1 $2 tone 220 .3 run .2 set Speed=2 run .5 set Speed=1 run .5 raw $d/$3 > /dev/null; }
plays offline 0 one; plays offline 0 two; plays offline 1 bounce
cmp -s $d/one $d/two && cmp -s $d/one $d/bounce && [[ -s $d/one ]] && echo "ok   the same each time" || { echo "FAIL it differs from one time to the next"; exit 1; }
expect 'Speed = 2.0000' open click 452 150 get Speed
expect 'Speed = 1.0000' open click 408 120 get Speed
expect 'Speed = 0.0000' open click 452 150 click 364 150 get Speed
expect 'Drive = 0.[5-9]*' open drag 590 146 -30 get Drive
expect 'Drive = 0.4000' open drag 590 146 -30 twice 590 146 get Drive
expect 'Balance = 0.[6-9]*' open drag 554 256 -30 get Balance
expect 'Mic Distance = 0.[0-4]*' open drag 362 256 30 get 'Mic Distance'
host open tone 440 .3 shot target/check/rotorle63.png
