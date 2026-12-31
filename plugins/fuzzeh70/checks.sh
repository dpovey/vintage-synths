# What scripts/check.sh tries with this plug-in, with its functions
use Fuzz-Eh70 aufx:Fz70
# a sound ten times as soft comes out about as loud; each version sounds as itself; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Fz70 aufx1:Fz70 aufx11:Fz70; do
  through '*peak 0.1[67]* *' tone 440 .1 run .5 run .5
  through '*peak 0.26* *' tone 440 .01 set Sustain=1 set Version=0 run .5 run .5
  through '*peak 0.16* *' tone 440 .01 set Sustain=1 set Version=1 run .5 run .5
  through '*peak 0.16* *' tone 440 .01 set Sustain=1 set Version=2 run .5 run .5
  through '*peak 0.21* *' tone 440 .01 set Sustain=1 set Version=3 run .5 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' set Sustain=1 tone 440 .3 run .5 tone 0 0 run 2.5 run .5
done
SUB=aufx11:Fz70; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Fz70
host tone 440 .3 run .1 info | grep -qx 'tail 3.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Sustain=.7 set Tone=.3 set Volume=.4 set Version=2 set On=0 tone 440 .3 run .1 state
expect 'Volume = 0.[4-9]*' open drag 168 100 -30 get Volume
expect 'Tone = 0.5000' open drag 280 100 -30 twice 280 100 get Tone
expect 'Sustain = 0.[1-4]*' open drag 392 100 30 get Sustain
expect 'Version = [23].0000' open drag 168 386 -60 get Version
expect 'Version = 1.0000' open drag 168 386 -60 twice 168 386 get Version
expect 'On = 0.0000' open click 280 402 get On
host open tone 440 .3 shot target/check/fuzzeh70.png
