# What scripts/check.sh tries with this plug-in, with its functions
use String-A74 St74
# all 49 keys at once with every register on; the last one still adds its note
all49=(); for ((n = 36; n < 85; n++)); do all49+=(midi 90 $(printf %x $n) 64); done
host set Contrabass=1 set Cello=1 set Trumpet=1 set Horn=1 $all49 run 1 state
last() { host $@ run 1 | sed -n 's/ cpu.*//p'; }
[[ $(last $all49) != $(last ${all49[1,-4]}) ]] && echo "ok   49 keys" || { echo "FAIL the 49th key is silent"; exit 1; }
host open midi 90 30 64 midi 90 37 64 midi 90 40 64 shot target/check/stringa74.png
# buttons, sliders that lie on their sides, and the switch for the output
expect 'Violin = 0.0000' open click 1070 164 get Violin
expect 'Cello = 1.0000' open click 508 164 get Cello
expect 'Modulation = 0.0000' open click 1267 290 get Modulation
expect 'Output = 1.0000' open click 1275 354 get Output
expect 'Crescendo = 0.5*' open pull 672 164 40 0 get Crescendo
expect 'Volume = 0.3[89]*' open pull 939 164 -15 0 get Volume
expect 'Volume = 0.6000' open drag 939 164 -30 get Volume   # up and down does nothing
# only the low end of each range is the note; its overtones cross zero more often
bent '2[12]?-* 24?-* ' set Modulation=0 set Violin=0 run .3 run .5 midi E0 7F 7F run .3 run .5
host open hold 320 370 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey fader waits until it reaches the slider
expect 'Crescendo = 0.0000' open midi BF 06 40 run .1 click 700 40 get Crescendo
expect 'Crescendo = 0.5*' open midi BF 06 00 run .1 midi BF 06 40 run .1 click 700 40 click 700 40 get Crescendo
use String-A74 St74; has_effects 174 356 1213 157
