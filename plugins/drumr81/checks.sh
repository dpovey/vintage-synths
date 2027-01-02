# What scripts/check.sh tries with this plug-in, with its functions
use Drum-R81 Dr81
host set 'Bass Level=0.7' set 'Last Step=11' set 'Pattern A Bass=17' set 'Fill Snare=65535' midi 90 24 64 run 1 state
expect 'Bass Level = 0.[8-9]*' open drag 249 250 -20 get 'Bass Level'
expect 'Accent = 0.[7-9]*' open drag 122 250 -20 get Accent
expect 'Run = 1.0000' open click 98 626 get Run
expect 'Vary = 1.0000' open click 267 388 get Vary
expect 'Scale = 3.0000' open click 832 388 get Scale
expect 'Quality = 1.0000' open click 1114 388 click 1161 111 run .1 get Quality
# a patch leaves START BY and QUALITY alone, and nothing else
says 'start=1 quality=1 write=0' set 'Start By=1' set Quality=1 set 'Pattern Write=1' run .1 ctl '{"cmd":"patch","name":"silver commuter"}'
# pushing a drum's button chooses its row, and the sixteen below write it and take it out again
expect 'Pattern A Bass = 17.0000' open click 178 626 click 398 626 get 'Pattern A Bass'
expect 'Pattern A Bass = 1.0000' open click 178 626 click 398 626 click 398 626 get 'Pattern A Bass'
expect 'Pattern A Snare = 32768.0000' open click 268 490 click 1003 626 get 'Pattern A Snare'
expect 'Pattern A Closed Hi-Hat = 1.0000' open click 1132 490 click 178 626 get 'Pattern A Closed Hi-Hat'
# the drawer; CLEAR empties the pattern that is written, once it has been pushed twice
expect 'Pattern A Snare = 4.0000' open click 1127 626 run .1 click 288 780 get 'Pattern A Snare'
expect 'Pattern A Bass = 1.0000' open click 178 626 click 1127 626 run .1 click 1122 894 get 'Pattern A Bass'
expect 'Pattern A Bass = 0.0000' open click 178 626 click 1127 626 run .1 click 1122 894 click 1122 894 get 'Pattern A Bass'
hat='Closed Hi-Hat'
strokes x-x--- set 'Start By=1' play 0
strokes ------ set 'Start By=1'
strokes ------ play 0
strokes x-x--- play 4 midi 90 18 64
strokes x-xx-x set 'Start By=1' set 'Last Step=2' play 0          # the host counts the last step from 0
finer midi 90 26 64
host open click 107 490 run .1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel button" || { echo "FAIL panel button is silent"; exit 1; }
# every drum at once, for the CPU
all=(set Run=1 set 'Tempo=0.3'); for r in Accent Bass Snare 'Low Tom' 'Hi Tom' Cymbal 'Open Hi-Hat' 'Closed Hi-Hat'; do all+=(set "Pattern A $r=65535"); done
host $all run 1
host open ctl '{"cmd":"patch","name":"silver commuter"}' midi 90 18 64 run 1.05 shot target/check/drumr81.png
host open ctl '{"cmd":"patch","name":"silver commuter"}' click 1127 626 run .1 midi 90 18 64 run 1.2 shot target/check/drumr81-pattern.png
use Drum-R81 Dr81; has_effects 895 52 1110 300
