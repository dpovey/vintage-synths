# What scripts/check.sh tries with this plug-in, with its functions
use Drum-R83 Dr83
# no article holds its lists of parts, so the netlists do that were typed for ngspice
python3 scripts/drumr83_circuits.py parts || exit 1
host set 'Bass Tune=0.7' set 'Last Step=11' set 'Pattern A Bass=17' set 'Fill Snare=65535' set 'Pattern A Flam=17' midi 90 24 64 run 1 state
expect 'Bass Tune = 0.[5-9]*' open drag 93 222 -20 get 'Bass Tune'
expect 'Ride Tune = 0.[6-9]*' open drag 1146 330 -20 get 'Ride Tune'
expect 'Run = 1.0000' open click 98 474 get Run
expect 'Shuffle = 1.0000' open click 779 462 get Shuffle
expect 'Quality = 1.0000' open click 998 462 click 1161 111 run .1 get Quality
# a patch leaves the outputs, START BY and QUALITY alone, and nothing else
says 'outputs=1 start=1 write=0' set Outputs=1 set 'Start By=1' set 'Pattern Write=1' run .1 ctl '{"cmd":"patch","name":"tin mine"}'
# pushing a drum's button chooses its row, and the sixteen below write it and take it out again
expect 'Pattern A Bass = 17.0000' open click 178 668 click 398 668 get 'Pattern A Bass'
expect 'Pattern A Bass = 1.0000' open click 178 668 click 398 668 click 398 668 get 'Pattern A Bass'
expect 'Pattern A Snare = 32768.0000' open click 187 568 click 1003 668 get 'Pattern A Snare'
expect 'Pattern A Ride = 1.0000' open click 1156 568 click 178 668 get 'Pattern A Ride'
# the drawer; CLEAR empties the pattern that is written, once it has been pushed twice
expect 'Pattern A Snare = 4.0000' open click 1127 668 run .1 click 288 780 get 'Pattern A Snare'
expect 'Pattern A Bass = 1.0000' open click 178 668 click 1127 668 run .1 click 1122 934 get 'Pattern A Bass'
expect 'Pattern A Bass = 0.0000' open click 178 668 click 1127 668 run .1 click 1122 934 click 1122 934 get 'Pattern A Bass'
hat='Closed Hi-Hat'
strokes x-x--- set 'Start By=1' play 0
strokes ------ set 'Start By=1'
strokes ------ play 0
strokes x-x--- play 4 midi 90 18 64
strokes x-xx-x set 'Start By=1' set 'Last Step=2' play 0          # the host counts the last step from 0
# the mix and ten outputs: the bass drum's is the first, the ride's the last
[[ $(host info | grep '^outputs') == 'outputs 11' ]] && echo "ok   11 outputs" || { echo "FAIL outputs"; exit 1; }
[[ $(loud midi 90 24 64 run .3) == 0.[1-9]* && $(loud hear 1 midi 90 24 64 run .3) == 0.0000 && $(loud set Outputs=1 midi 90 24 64 run .3) == 0.0000 \
  && $(loud set Outputs=1 hear 1 midi 90 24 64 run .3) == 0.*[1-9]* && $(loud set Outputs=1 hear 10 midi 90 33 64 run .3) == 0.*[1-9]* \
  && $(loud set Outputs=1 hear 2 midi 90 24 64 run .3) == 0.0000 ]] && echo "ok   outputs" || { echo "FAIL outputs"; exit 1; }
finer midi 90 26 64
host open click 84 568 run .1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel button" || { echo "FAIL panel button is silent"; exit 1; }
# every drum at once, for the CPU
all=(set Run=1 set 'Tempo=0.3'); for r in Accent Bass Snare 'Low Tom' 'Mid Tom' 'Hi Tom' 'Rim Shot' 'Hand Clap' 'Closed Hi-Hat' 'Open Hi-Hat' Crash Ride Flam; do all+=(set "Pattern A $r=65535"); done
host $all run 1
host open ctl '{"cmd":"patch","name":"tin mine"}' midi 90 18 64 run 1.05 shot target/check/drumr83.png
host open ctl '{"cmd":"patch","name":"tin mine"}' click 1127 668 run .1 midi 90 18 64 run 1.2 shot target/check/drumr83-pattern.png
use Drum-R83 Dr83; has_effects 895 52 1110 300
