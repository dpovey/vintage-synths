# What scripts/check.sh tries with this plug-in, with its functions
use Drive-Ib79 aufx:Di79
# a soft sound comes up, the more so at full DRIVE; each version sounds as itself; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Di79 aufx1:Di79 aufx11:Di79; do
  through '*peak 0.29* *' tone 440 .1 run .5 run .5
  through '*peak 0.169* *' tone 440 .01 set Drive=1 set Version=0 run .5 run .5
  through '*peak 0.174* *' tone 440 .01 set Drive=1 set Version=1 run .5 run .5
  through '*peak 0.20[67]* *' tone 440 .01 set Drive=1 set Version=2 run .5 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' set Drive=1 set Version=1 tone 440 .3 run .5 tone 0 0 run 5.5 run .5
done
SUB=aufx11:Di79; through '*L-R 0.0000 *' tone 440 .3 run .5 run 1
SUB=aufx:Di79
host tone 440 .3 run .1 info | grep -qx 'tail 6.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Drive=.7 set Tone=.3 set Level=.4 set Version=2 set On=0 tone 440 .3 run .1 state
expect 'Drive = 0.[6-9]*' open drag 168 100 -30 get Drive
expect 'Tone = 0.5000' open drag 280 100 -30 twice 280 100 get Tone
expect 'Level = 0.[4-7]*' open drag 392 100 30 get Level
expect 'Version = 2.0000' open drag 168 386 -190 get Version
expect 'Version = 0.0000' open drag 168 386 -190 twice 168 386 get Version
expect 'On = 0.0000' open click 280 402 get On
host open tone 440 .3 shot target/check/driveib79.png
