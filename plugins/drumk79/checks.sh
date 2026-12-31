# What scripts/check.sh tries with this plug-in, with its functions
use Drum-K79 Dr79
host set 'Rhythm=6' set 'Bass Drum Decay=0.8' set 'Last Step=11' set 'Steps A Bass Drum=17' set 'Steps Fill Snare Drum=65535' midi 90 24 64 run 1 state
expect 'Bass Drum Decay = 0.6*' open drag 150 172 -20 get 'Bass Drum Decay'
# the sixteen buttons and the three coloured ones
expect 'Rhythm = 8.0000' open click 110 564 get Rhythm
expect 'Variation = 2.0000' open click 618 585 get Variation
expect 'Plays = 1.0000' open click 881 97 get Plays
expect 'Run = 0.0000' open click 1044 620 click 1044 620 get Run
expect 'Auto Fill = 3.0000' open click 1103 97 get 'Auto Fill'
# the drawer: a cell puts a stroke in and takes it out, WRITE chooses the pattern, CLEAR empties it once it has been pushed twice
expect 'Steps A Bass Drum = 17.0000' open click 620 31 run .1 click 268 839 click 467 839 get 'Steps A Bass Drum'
expect 'Steps A Bass Drum = 1.0000' open click 620 31 run .1 click 268 839 click 467 839 click 467 839 get 'Steps A Bass Drum'
expect 'Steps Fill Closed Hi-Hat = 32768.0000' open click 620 31 run .1 click 186 757 click 1012 992 get 'Steps Fill Closed Hi-Hat'
expect 'Steps A Bass Drum = 1.0000' open click 620 31 run .1 click 268 839 click 270 760 get 'Steps A Bass Drum'
expect 'Steps A Bass Drum = 0.0000' open click 620 31 run .1 click 268 839 click 270 760 click 270 760 get 'Steps A Bass Drum'
# another patch leaves OUTPUTS, START BY, KEY TOUCH and QUALITY alone, but not the rest
expect 'Outputs = 1.0000' open set Outputs=1 click 1143 31 run .1 get Outputs
expect 'Start = 1.0000' open set Start=1 click 1143 31 run .1 get Start
expect 'Key Touch = 1.0000' open set 'Key Touch=1' click 1143 31 run .1 get 'Key Touch'
expect 'Quality = 1.0000' open click 1120 226 click 1143 31 run .1 get Quality
expect 'Accent = 0.[358]*' open set Accent=0 click 1143 31 run .1 get Accent
# at this tempo a sixteenth is 20 blocks: which of the first six steps start a stroke
own=(set Plays=1 set 'Closed Hi-Hat Decay=0' set 'Steps A Closed Hi-Hat=5')
strokes() { local want="$1"; shift; local a=() i; for ((i = 0; i < 6; i++)); do a+=(run .10666); done
  local got=$(host tempo 140.625 $own "$@" $a | sed -n 's/^run 0.11.*peak \([^ ]*\).*/\1/p' | awk '{printf ($1 < 0.02) ? "-" : "x"}')
  [[ $got == $want ]] && echo "ok   steps: $got" || { echo "FAIL steps: wanted $want, got $got"; exit 1; }; }
strokes x-x--- set Start=1 play 0
strokes ------ set Start=1
strokes ------ play 0
strokes x-x--- set 'Tempo=0.387019' set Run=1       # its own tempo while the song stands still
strokes x-x--- play 4 midi 90 18 64
strokes x-xx-x set Start=1 set 'Last Step=2' play 0          # the host counts the last step from 0
# a rhythm needs no steps; an output for each drum
loud() { host "$@" | sed -n 's/^run.*peak \([^ ]*\).*/\1/p' | tail -1; }
[[ $(loud run .5) == 0.0000 && $(loud set Run=1 run .5) == 0.[1-9]* ]] && echo "ok   a rhythm" || { echo "FAIL no rhythm, or one before START"; exit 1; }
[[ $(host info | grep '^outputs') == 'outputs 11' ]] && echo "ok   11 outputs" || { echo "FAIL outputs"; exit 1; }
[[ $(loud midi 90 24 64 run .3) == 0.[1-9]* && $(loud hear 1 midi 90 24 64 run .3) == 0.0000 && $(loud set Outputs=1 midi 90 24 64 run .3) == 0.0000 \
  && $(loud set Outputs=1 hear 1 midi 90 24 64 run .3) == 0.*[1-9]* && $(loud set Outputs=1 hear 10 midi 90 24 64 run .3) == 0.0000 ]] && echo "ok   outputs" || { echo "FAIL outputs"; exit 1; }
finer midi 90 26 64
# a name on the panel plays its drum; a Launchkey knob waits until it reaches the control
host open click 150 76 run .1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel name" || { echo "FAIL panel name is silent"; exit 1; }
expect 'Bass Drum Tune = 0.5000' open midi BF 15 10 run .1 click 1000 300 get 'Bass Drum Tune'
# the control socket takes a row of steps as text
host open ctl '{"cmd":"set","values":{"cb_2":"x..x"}}' run .1 ctl '{"cmd":"get"}' | grep -q '"text":"x..x............","value":9.0' && echo "ok   a row as text" || { echo "FAIL a row as text"; exit 1; }
# every drum at once, for the CPU
all=(set Plays=1 set Run=1 set 'Tempo=0.3'); for r in Accent 'Bass Drum' 'Snare Drum' 'Low Tom' 'High Tom' 'Rim Shot' 'Cow Bell' Claves Cymbal 'Open Hi-Hat' 'Closed Hi-Hat'; do all+=(set "Steps A $r=65535"); done
host $all run 1
host open ctl '{"cmd":"patch","name":"plain bread"}' midi 90 18 64 run 1.05 shot target/check/drumk79.png
host open ctl '{"cmd":"patch","name":"slow giant"}' click 620 31 run .1 midi 90 18 64 run 1.2 shot target/check/drumk79-steps.png
use Drum-K79 Dr79; has_effects 735 31 1106 211
