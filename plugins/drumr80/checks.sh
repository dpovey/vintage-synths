# What scripts/check.sh tries with this plug-in, with its functions
use Drum-R80 Dr80
host set 'Bass Drum Decay=0.8' set 'Hi Tom Sound=1' set 'Last Step=11' set 'Pattern A Bass Drum=17' set 'Fill In Snare Drum=65535' midi 90 24 64 run 1 state
expect 'Bass Drum Decay = 0.6*' open drag 387 263 -20 get 'Bass Drum Decay'
expect 'Low Tom Sound = 1.0000' open click 535 259 get 'Low Tom Sound'
expect 'Run = 0.0000' open click 116 592 click 116 592 get Run
expect 'Basic Variation = 2.0000' open click 137 508 get 'Basic Variation'
expect 'Auto Fill In = 3.0000' open click 227 202 get 'Auto Fill In'
# the step buttons write the chosen instrument into the chosen pattern, and take it out again; a click on a name chooses
expect 'Pattern A Bass Drum = 17.0000' open click 293 590 click 491 590 get 'Pattern A Bass Drum'
expect 'Pattern A Bass Drum = 1.0000' open click 293 590 click 491 590 click 491 590 get 'Pattern A Bass Drum'
expect 'Pattern A Snare Drum = 32768.0000' open click 460 331 click 1037 590 get 'Pattern A Snare Drum'
expect 'Pattern A Closed Hihat = 1.0000' open click 229 183 click 293 590 get 'Pattern A Closed Hihat'
expect 'Pattern A Low Tom = 1.0000' open click 535 331 click 293 590 get 'Pattern A Low Tom'
expect 'Low Tom Sound = 0.0000' open click 535 331 get 'Low Tom Sound'
# another kit leaves OUTPUTS, START BY and QUALITY alone, from the panel and from a script, but not the rest
expect 'Outputs = 1.0000' open set Outputs=1 set Start=1 click 1157 31 run .1 get Outputs
expect 'Start = 1.0000' open set Outputs=1 set Start=1 click 1157 31 run .1 get Start
expect 'Quality = 1.0000' open click 350 374 click 1157 31 run .1 get Quality
expect 'Pre-Scale = 2.0000' open set Pre-Scale=0 click 1157 31 run .1 get Pre-Scale
host open set Outputs=1 run .1 ctl '{"cmd":"patch","name":"rust belt"}' run .1 ctl '{"cmd":"get"}' | grep -q '"text":"Apart"' && echo "ok   a kit from a script" || { echo "FAIL a kit from a script"; exit 1; }
expect 'Fill In Bass Drum = 1.0000' open click 137 115 click 293 590 get 'Fill In Bass Drum'
# the drawer; PATTERN CLEAR empties the pattern that is written, once it has been pushed twice
expect 'Pattern A Low Tom = 4.0000' open click 500 31 run .1 click 392 809 get 'Pattern A Low Tom'
expect 'Pattern A Bass Drum = 1.0000' open click 293 590 click 98 212 get 'Pattern A Bass Drum'
expect 'Pattern A Bass Drum = 0.0000' open click 293 590 click 98 212 click 98 212 get 'Pattern A Bass Drum'
# at this tempo a sixteenth is 20 blocks: which of the first six steps start a stroke
strokes() { local want="$1"; shift; local a=() i; for ((i = 0; i < 6; i++)); do a+=(run .10666); done
  local got=$(host tempo 140.625 set 'Closed Hihat Level=1' set 'Pattern A Closed Hihat=5' "$@" $a | sed -n 's/^run 0.11.*peak \([^ ]*\).*/\1/p' | awk '{printf ($1 < 0.02) ? "-" : "x"}')
  [[ $got == $want ]] && echo "ok   pattern: $got" || { echo "FAIL pattern: wanted $want, got $got"; exit 1; }; }
strokes x-x--- set 'Start=1' play 0
strokes ------ set 'Start=1'
strokes ------ play 0
strokes x-x--- set 'Tempo=0.387019' set Run=1       # its own tempo while the song stands still
strokes x-x--- play 4 midi 90 18 64
strokes x-xx-x set Start=1 set 'Last Step=2' play 0          # the host counts the last step from 0
# a step is as loud as the same key at velocity 64, and each channel has an output
loud() { host "$@" | sed -n 's/^run.*peak \([^ ]*\).*/\1/p' | tail -1; }
[[ $(host info | grep '^outputs') == 'outputs 12' ]] && echo "ok   12 outputs" || { echo "FAIL outputs"; exit 1; }
[[ $(loud midi 90 24 64 run .3) == 0.[1-9]* && $(loud hear 1 midi 90 24 64 run .3) == 0.0000 && $(loud set Outputs=1 midi 90 24 64 run .3) == 0.0000 \
  && $(loud set Outputs=1 hear 1 midi 90 24 64 run .3) == 0.*[1-9]* && $(loud set Outputs=1 hear 11 midi 90 24 64 run .3) == 0.0000 ]] && echo "ok   outputs" || { echo "FAIL outputs"; exit 1; }
finer midi 90 26 64
# a name on the panel plays its drum; a Launchkey knob waits until it reaches the control
host open click 387 331 run .1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel name" || { echo "FAIL panel name is silent"; exit 1; }
expect 'Bass Drum Tone = 0.5000' open midi BF 15 10 run .1 click 700 30 get 'Bass Drum Tone'
# the control socket takes a row of steps as text
host open ctl '{"cmd":"set","values":{"cb_2":"x..x"}}' run .1 ctl '{"cmd":"get"}' | grep -q '"text":"x..x............","value":9.0' && echo "ok   a row as text" || { echo "FAIL a row as text"; exit 1; }
# every channel at once, for the CPU
all=(set Run=1 set 'Tempo=0.3'); for r in Accent 'Bass Drum' 'Snare Drum' 'Low Tom' 'Mid Tom' 'Hi Tom' 'Rim Shot' 'Hand Clap' 'Cow Bell' Cymbal 'Open Hihat' 'Closed Hihat'; do all+=(set "Pattern A $r=65535"); done
host $all run 1
host open ctl '{"cmd":"patch","name":"night bakery"}' midi 90 18 64 run 1.05 shot target/check/drumr80.png
host open ctl '{"cmd":"patch","name":"broken lift"}' click 500 31 run .1 midi 90 18 64 run 1.2 shot target/check/drumr80-pattern.png
use Drum-R80 Dr80; has_effects 635 31 1106 211
