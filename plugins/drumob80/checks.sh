# What scripts/check.sh tries with this plug-in, with its functions
use Drum-Ob80 Do80
host set 'Bass Tune=0.7' set 'Last Step=11' set 'Pattern A Bass=17' set 'Fill Snare=65535' midi 90 24 64 run 1 state
expect 'Bass Level = 0.[1-7]*' open drag 80 188 40 get 'Bass Level'
expect 'Snare Tune = 0.[6-9]*' open drag 148 40 -20 get 'Snare Tune'
expect 'Run = 1.0000' open click 909 499 get Run
expect 'Run = 0.0000' open click 909 499 click 909 499 get Run
# a patch leaves the outputs and START BY alone, and nothing else
says 'bass_level=0.8 outputs=1 start=1 write=0' set 'Bass Level=0.33' set Outputs=1 set 'Start By=1' set 'Pattern Write=1' run .1 ctl '{"cmd":"patch","name":"night courier"}'
# a keyboard's fader waits until it reaches the value
expect 'Bass Level = 0.80*' open midi BF 05 10 run .1 click 700 30 get 'Bass Level'
expect 'Bass Level = 0.7*'  open midi BF 05 10 run .1 midi BF 05 7F run .1 midi BF 05 60 run .1 click 700 30 click 700 30 get 'Bass Level'
# pushing a drum's button chooses its row
expect 'Pattern A Snare = 32768.0000' open click 148 406 click 1003 668 get 'Pattern A Snare'
expect 'Pattern A Clave = 1.0000' open click 624 486 click 178 668 get 'Pattern A Clave'
# the keypad loads the patch with that number: 03
says 'tempo=104' click 1100 367 click 1161 322
# the arrows go around, from Init, which the first push loads: before it comes the last patch, and after that Init again
says 'tempo=100' click 1039 367 run .1 click 1039 367
says 'tempo=112 bass_level=0.8' set 'Bass Level=0.33' click 1039 367 run .1 click 1039 367 run .1 click 1161 367
hat='Closed Hi-Hat' clear=1036 names=(Accent Bass Snare Rimshot Claps 'Closed Hi-Hat' 'Open Hi-Hat' 'Lo Tom' 'Mid Tom' 'Hi Tom' Ride Crash Cowbell Shaker Tambourine 'Lo Conga' 'Hi Conga' Clave Timbale)
sampled 15 17
host open click 80 406 run .1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel button" || { echo "FAIL panel button is silent"; exit 1; }
host open ctl '{"cmd":"patch","name":"night courier"}' midi 90 18 64 run 1.05 shot target/check/drumob80.png
host open ctl '{"cmd":"patch","name":"night courier"}' click 1127 668 run .1 midi 90 18 64 run 1.2 shot target/check/drumob80-pattern.png
use Drum-Ob80 Do80; has_effects 895 52 1110 348
