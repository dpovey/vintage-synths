# What scripts/check.sh tries with this plug-in, with its functions
use Filter-Ma74 aufx:Fm74
# a loud sound opens the filter and a soft one leaves it shut; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Fm74 aufx1:Fm74 aufx11:Fm74; do
  through '*peak 0.0[0-3]* *' tone 3000 .1 set 'Filter Range=0' run .5 run .5
  through '*peak 0.[3-6]* *' tone 3000 .1 set 'Filter Range=0.9' run .5 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run 1 run .5
done
SUB=aufx11:Fm74; through '*L-R 0.0000 *' set Mode=1 tone 440 .3 run .5 run 1
SUB=aufx:Fm74
host tone 440 .3 run .1 info | grep -qx 'tail 2.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
# SAMPLE/HOLD goes to a new place at each beat of its own clock, or at each quarter of the song; at this tempo that is 80 blocks, and this says in which tenths of a second the loudness changes: at a jump, or in the one after, and nowhere else
steps() { local want="$1"; shift; local a=() i; for ((i = 0; i < 16; i++)); do a+=(run .106666); done
  local got=$(host tempo 140.625 set Mode=1 tone 700 .9 "$@" $a | sed -n 's/^run 0.1.*peak \([^ ]*\).*/\1/p' | awk 'NR > 1 {d = $1 / was; printf (d > 1.005 || d < .995) ? "x" : "-"} {was = $1}')
  [[ $got == ${~want} && $got == *x*x*x* ]] && echo "ok   steps: $got" || { echo "FAIL steps: wanted $want, got $got"; exit 1; }; }
steps '?--??--??--??--' set 'Song Sync=3' play 0
steps '???--??--??--??' set 'Song Sync=3' play .5
host set 'Filter Range=.7' set 'S/H Speed=.3' set Mode=1 set On=0 set 'Song Sync=4' set 'S/H Spread=.7' set 'S/H Middle=.6' set Level=.4 tone 440 .3 run .1 state
expect 'Filter Range = 0.[5-9]*' open drag 487 112 -30 get 'Filter Range'
expect 'S/H Speed = 0.9000' open drag 487 318 30 twice 487 318 get 'S/H Speed'
expect 'Mode = 1.0000' open click 498 222 get Mode
expect 'Mode = 0.0000' open click 498 222 run .1 click 470 222 get Mode
expect 'On = 0.0000' open click 253 258 get On
expect 'Song Sync = [1-7].0000' open drag 145 520 -30 get 'Song Sync'
expect 'S/H Spread = 0.[5-9]*' open drag 275 520 -30 get 'S/H Spread'
expect 'S/H Middle = 0.[3-9]*' open drag 405 520 -30 get 'S/H Middle'
expect 'Level = 0.[1-5]*' open drag 535 520 30 get Level
host open tone 440 .3 shot target/check/filterma74.png
