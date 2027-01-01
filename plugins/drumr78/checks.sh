# What scripts/check.sh tries with this plug-in, with its functions
use Drum-R78 Dr78
host set 'Rhythm=14' set 'And Rhythm=5' set 'Variation=10' set 'Guiro=1' set 'Metallic Beat=1' set 'Program II Track 1 Clocks 1-16=585' midi 90 24 64 run 1 state
expect 'Volume = 0.[0-6]*' open drag 320 212 30 get Volume
expect 'Run = 1.0000' open click 1098 288 get Run
# a rhythm's button, and two of them by hand
expect 'Rhythm = 6.0000' open click 288 526 get Rhythm
expect 'Rhythm = 3.0000' open click 824 438 get Rhythm
expect 'Cancel Bass Drum = 1.0000' open click 800 326 get 'Cancel Bass Drum'
expect 'Variation = 2.0000' open click 106 160 get Variation
expect 'Program = 2.0000' open click 476 336 get Program
expect 'Quality = 1.0000' open click 998 42 click 1172 434 run .1 get Quality
# a patch leaves the outputs, START BY and QUALITY alone, and nothing else
says 'outputs=1 start=1 write=0' set Outputs=1 set 'Start By=1' set 'Program Write=1' run .1 ctl '{"cmd":"patch","name":"slow lift"}'
# the drawer: a cell puts a stroke in and takes it out; CLEAR empties the program that is written, once it has been pushed twice
expect 'Program I Track 1 Clocks 1-16 = 2.0000' open click 630 33 run .1 click 211 738 get 'Program I Track 1 Clocks 1-16'
expect 'Program I Track 1 Clocks 1-16 = 0.0000' open click 630 33 run .1 click 211 738 click 211 738 get 'Program I Track 1 Clocks 1-16'
expect 'Program I Track 4 Clocks 81-96 = 32768.0000' open click 630 33 run .1 click 1151 822 get 'Program I Track 4 Clocks 81-96'
expect 'Program I Track 1 Clocks 1-16 = 2.0000' open click 630 33 run .1 click 211 738 click 260 680 get 'Program I Track 1 Clocks 1-16'
expect 'Program I Track 1 Clocks 1-16 = 0.0000' open click 630 33 run .1 click 211 738 click 260 680 click 260 680 get 'Program I Track 1 Clocks 1-16'
# the mix and the two jacks
[[ $(host info | grep '^outputs') == 'outputs 3' ]] && echo "ok   3 outputs" || { echo "FAIL outputs"; exit 1; }
[[ $(loud midi 90 36 64 run .3) == 0.[0-9]*[1-9]* && $(loud hear 1 midi 90 36 64 run .3) == 0.0000 && $(loud set Outputs=2 midi 90 36 64 run .3) == 0.0000 \
  && $(loud set Outputs=2 hear 1 midi 90 36 64 run .3) == 0.*[1-9]* && $(loud set Outputs=2 hear 2 midi 90 36 64 run .3) == 0.*[1-9]* ]] && echo "ok   outputs" || { echo "FAIL outputs"; exit 1; }
finer midi 90 36 64
host open click 70 595 run .1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel button" || { echo "FAIL panel button is silent"; exit 1; }
# two rhythms and all that can be added, for the CPU
host set Run=1 set 'Tempo=0.6' set Rhythm=14 set 'And Rhythm=14' set 'Metallic Beat=1' set Tambourine=1 set Guiro=1 run 1
host open ctl '{"cmd":"patch","name":"mirror ball repairs"}' midi 90 24 64 run 1.05 shot target/check/drumr78.png
host open ctl '{"cmd":"patch","name":"rain on the porch"}' click 630 33 run .1 midi 90 24 64 run 1.2 shot target/check/drumr78-program.png
use Drum-R78 Dr78; has_effects 751 33 1110 300
