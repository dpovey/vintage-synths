# What scripts/check.sh tries with this plug-in, with its functions
use Bass-R81 Ba81
host set Mode=1 set 'Step 1 Time=1' set 'Step 2 Time=1' set 'Step 2 Accent=1' set 'Step 2 Slide=1' set 'Step 3 Time=2' midi 90 24 64 run 1 state
expect 'Cut Off Freq = 0.5*' open drag 447 73 -30 get 'Cut Off Freq'
expect 'Waveform = 1.0000' open click 178 62 get Waveform
expect 'Mode = 2.0000' open click 588 247 get Mode
expect 'Step = 0.0000' open click 300 205 get Step
# how late its notes start is reported unless REPORT LATENCY is off; the host hears of a change while it plays; and a patch leaves it alone
got=$(host run .1 info set 'Report Latency=0' midi 90 24 64 run .3 info set 'Report Latency=1' run .3 info | sed -n 's/^latency \(.*\) samples/\1/p; s/^told of another \(.*\) times/\1/p' | tr '\n' ' ')
[[ $got == '720 0 12 1 720 2 ' ]] && echo "ok   latency" || { echo "FAIL latency: $got"; exit 1; }
expect 'Report Latency = 0.0000' open click 234 62 click 1163 48 run .1 get 'Report Latency'
expect 'Run = 1.0000' open click 90 451 get Run
expect 'Run = 0.0000' open click 90 451 click 90 451 get Run
# writing: in PITCH MODE a key writes its note and goes on; TIME MODE makes a tie; accents and slides go to the step that is chosen
expect 'Step 2 Note = 2.0000' open click 207 373 click 297 451 click 363 451 get 'Step 2 Note'
expect 'Step 2 Time = 1.0000' open click 207 373 click 297 451 click 363 451 get 'Step 2 Time'
expect 'Step 2 Time = 2.0000' open click 1013 357 click 820 451 click 884 451 get 'Step 2 Time'
expect 'Step 3 Slide = 1.0000' open click 347 505 click 1013 451 get 'Step 3 Slide'
expect 'Step 3 Accent = 1.0000' open click 347 505 click 949 451 get 'Step 3 Accent'
# PATTERN CLEAR asks once more, and only if nothing else is pushed in between
wrote=(click 207 373 click 363 451)
expect 'Step 1 Note = 2.0000' open $wrote click 90 373 get 'Step 1 Note'
expect 'Step 1 Note = 2.0000' open $wrote click 90 373 click 183 451 click 90 373 get 'Step 1 Note'
expect 'Step 1 Note = 0.0000' open $wrote click 90 373 click 90 373 get 'Step 1 Note'
# the drawer's grid: a cell is a note, the same cell again a rest
expect 'Step 1 Note = 7.0000' open click 1069 92 run .1 click 140 677 get 'Step 1 Note'
expect 'Step 1 Time = 1.0000' open click 1069 92 run .1 click 140 677 get 'Step 1 Time'
expect 'Step 1 Time = 0.0000' open click 1069 92 run .1 click 140 677 click 140 677 get 'Step 1 Time'
expect 'Steps = 1[0-5].0000' open click 1069 92 run .1 drag 1132 634 20 get Steps
# the song starts the pattern: A3 C4 (rest) G3 in eighths, over four steps, which the host counts from 0; a held key moves it, from C1
line=(set Resonance=0 set 'Env Mod=0' set 'Cut Off Freq=0.8' set Step=0 set Steps=3 set 'Step 1 Note=9' set 'Step 1 Octave=1' set 'Step 1 Time=1'
  set 'Step 2 Note=12' set 'Step 2 Octave=1' set 'Step 2 Time=1' set 'Step 4 Note=7' set 'Step 4 Octave=1' set 'Step 4 Time=1')
row() { local want="$1"; shift; local a=() i; for ((i = 0; i < 5; i++)); do a+=(run .02 run .06 run .1333); done
  local got=$(host tempo 140.625 "$@" $a | sed -n 's/^run 0.06.*peak \([^ ]*\).*pitch \(.*\)\.. to \(.*\)\.. Hz.*/\1 \2/p' | awk '{print ($1 < 0.0005) ? "-" : $2}' | tr '\n' ' ')
  [[ $got == ${~want} ]] && echo "ok   pattern: $got" || { echo "FAIL pattern: wanted $want, got $got"; exit 1; }; }
row '2[12]? 2[56]? - 19? 2[12]? ' $line set Mode=2 play 0
row '- - - - - ' $line set Mode=2
row '29? 34? - 26? 29? ' $line set Mode=2 play 0 midi 90 29 40
host $line set Mode=1 midi 90 24 40 run 1 midi 80 24 0 run 1 run .5 | tail -1 | grep -q 'peak 0.0000' && echo "ok   the key ends it" || { echo "FAIL it goes on"; exit 1; }
# keys that overlap slide; the pitch wheel
bent '2[12]?-2[12]? 24[67]-24[67] 2[12]?-2[12]? ' run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
host open hold 297 451 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey knob waits until it reaches the cutoff
expect 'Cut Off Freq = 0.7*' open midi BF 15 10 run .1 midi BF 15 60 run .1 click 700 40 click 700 40 get 'Cut Off Freq'
# a patch while it plays, as in the manual's pictures
host open ctl '{"cmd":"patch","name":"first light"}' midi 90 24 64 run .9 shot target/check/bassr81.png
host open ctl '{"cmd":"patch","name":"hot wire"}' click 1069 92 run .1 midi 90 24 64 run .9 shot target/check/bassr81-pattern.png
use Bass-R81 Ba81; has_effects 971 92 1098 271
