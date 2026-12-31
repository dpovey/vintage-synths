# What scripts/check.sh tries with this plug-in, with its functions
use Drum-L82 Dr82
host set 'Snare Pan=0.2' set 'Last Step=11' set 'Pattern A Bass=17' set 'Fill Snare=65535' midi 90 24 64 run 1 state
expect 'Bass Level = 0.[1-7]*' open drag 669 495 40 get 'Bass Level'
expect 'Hi Tom Tune = 0.[6-9]*' open drag 742 236 -20 get 'Hi Tom Tune'
# the pan faders have left at the top, and the cap goes where the mouse does
expect 'Bass Pan = 0.[12]*' open drag 669 349 -10 get 'Bass Pan'
expect 'Bass Pan = 0.[78]*' open drag 669 349 10 get 'Bass Pan'
# the display opens the list of patches and an arrow leaves it open: the click after it loads the second one there
says 'tempo=88' click 1040 111 run .1 click 1161 111 run .1 click 110 226
expect 'Run = 1.0000' open click 596 552 get Run
# a Launchkey MK2's PLAY and STOP, pressed and let go
expect 'Run = 1.0000' open midi B0 73 7F run .1 midi B0 73 00 run .1 click 700 30 click 700 30 get Run
expect 'Run = 0.0000' open midi B0 73 7F run .1 midi B0 73 00 run .1 click 700 30 midi B0 72 7F run .1 midi B0 72 00 run .1 click 700 30 click 700 30 get Run
# its loop button is the FILL pad while it is held, and FAST FORWARD and REWIND load the next patch and the one before (the first press gives Init)
expect 'Fill In = 1.0000' open midi B0 74 7F run .1 click 700 30 click 700 30 get 'Fill In'
expect 'Fill In = 0.0000' open midi B0 74 7F run .1 midi B0 74 00 run .1 click 700 30 click 700 30 get 'Fill In'
says 'tempo=88' midi B0 71 7F run .1 midi B0 71 00 run .1 click 700 30 midi B0 71 7F run .1 midi B0 71 00 run .1 click 700 30 midi B0 71 7F run .1 midi B0 71 00 run .1 click 700 30
says 'tempo=138' midi B0 71 7F run .1 midi B0 71 00 run .1 click 700 30 midi B0 71 7F run .1 midi B0 71 00 run .1 click 700 30 midi B0 71 7F run .1 midi B0 71 00 run .1 click 700 30 midi B0 70 7F run .1 midi B0 70 00 run .1 click 700 30
# which snare: saved with the patch, and heard from the next stroke
expect 'Snare Chip = 1.0000' open click 101 311 get 'Snare Chip'
says 'snare_chip=1' ctl '{"cmd":"patch","name":"velvet rope"}'
says 'snare_chip=0' set 'Snare Chip=1' run .1 ctl '{"cmd":"patch","name":"revolving door"}'
expect 'Bass Level = 0.78*' open midi BF 05 10 run .1 click 700 30 get 'Bass Level'
expect 'Bass Level = 0.75*'  open midi BF 05 10 run .1 midi BF 05 7F run .1 midi BF 05 60 run .1 click 700 30 click 700 30 get 'Bass Level'
# pushing a drum's button chooses its row, and PERC gives the upper ones their other drums
expect 'Pattern A Open Hihat = 1.0000' open click 219 502 click 178 668 get 'Pattern A Open Hihat'
expect 'Pattern A Tambourine = 1.0000' open click 524 586 run .1 click 219 502 click 178 668 get 'Pattern A Tambourine'
hat=Hihat clear=1002 names=(Accent Bass Snare Sidestick Claps Hihat 'Open Hihat' 'Lo Tom' 'Mid Tom' 'Hi Tom' Ride Crash Cowbell Cabasa Tambourine 'Lo Conga' 'Hi Conga')
sampled 14 15
host open click 341 586 run .1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel button" || { echo "FAIL panel button is silent"; exit 1; }
host open ctl '{"cmd":"patch","name":"revolving door"}' midi 90 18 64 run 1.05 shot target/check/druml82.png
host open ctl '{"cmd":"patch","name":"revolving door"}' click 1127 668 run .1 midi 90 18 64 run 1.2 shot target/check/druml82-pattern.png
use Drum-L82 Dr82; has_effects 895 52 1110 300
