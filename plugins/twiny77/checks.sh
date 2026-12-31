# What scripts/check.sh tries with this plug-in, with its functions
use Twin-Y77 Tw77
# eight voices of two layers with everything on
all8=(); for n in 24 2b 30 34 37 3c 40 43; do all8+=(midi 90 $n 64); done
host $all8 run 1 state
host set 'Ring Modulation=0.5' set 'Tremolo/Chorus=1' set 'Sub Osc VCF=0.3' set 'II Square=1' $all8 run 1
# touch, from MIDI to sound: a harder key is louder; the same key pressed is louder and another's pressure is not; the pressure of
# the whole keyboard and the mod wheel do the same to every key, and letting go undoes it
level() { host set 'Voice Spread=0' set 'Touch VCO=0' "$@" run .4 | tail -1 | sed 's/.*rms \([^ ]*\).*/\1/'; }
soft=$(level midi 90 40 20 run .5) hard=$(level midi 90 40 7F run .5)
rest=$(level midi 90 40 40 run .5 run .2) other=$(level midi 90 40 40 run .5 midi A0 43 7F run .2)
key=$(level midi 90 40 40 run .5 midi A0 40 7F run .2) all=$(level midi 90 40 40 run .5 midi D0 7F 00 run .2) wheel=$(level midi 90 40 40 run .5 midi B0 01 7F run .2)
gone=$(level midi 90 40 40 run .5 midi A0 40 7F run .2 midi A0 40 00 run 1)
(( hard > 1.3 * soft && other == rest && key > 1.3 * rest && all == key && wheel == key && gone < 1.05 * rest )) &&
  echo "ok   touch: struck $soft $hard, resting $rest, pressed $key" || { echo "FAIL touch: $soft $hard, $rest $other, $key $all $wheel, $gone"; exit 1; }
one=(set 'II Level=0' set 'II After Level=0' set 'II Initial Level=0' set 'Voice Spread=0' set 'I LPF=0.3' set 'I After Level=0' set 'I After Brilliance=0')
# the ribbon counts from where the finger goes down, whichever place that is, and lets go again; the wheel bends
bent '2[12]?-2[12]? 26?-26? 2[12]?-2[12]? ' $one run .3 run .5 hold 500 453 50 0 run .3 run .5 drop run 1 run .5
bent '2[12]?-2[12]? 17?-17? 2[12]?-2[12]? ' $one run .3 run .5 hold 700 453 -50 0 run .3 run .5 drop run 1 run .5
bent '2[12]?-2[12]? 24[67]-24[67] ' $one run .3 run .5 midi E0 7F 7F run .3 run .5
# sliders, levers that go down for more, buttons, a rocker
expect 'I LPF = 0.[89]*' open drag 708 140 -22 get 'I LPF'
expect 'Sub Osc VCO = 0.[3-7]*' open drag 412 347 20 get 'Sub Osc VCO'
expect 'Tone I = 2.0000' open click 651 347 get 'Tone I'
expect 'Tone II = 2.0000' open click 651 379 get 'Tone II'
expect 'Tremolo/Chorus = 1.0000' open click 268 631 get 'Tremolo/Chorus'
# the lid opens on the memories, which take the place of the panels' sliders
expect 'I LPF = 0.5000' open click 183 276 drag 708 140 -22 get 'I LPF'
host open click 183 276 shot target/check/twiny77_lid.png
host open hold 320 640 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey fader waits until it reaches the control
expect 'Volume = 0.7000' open midi BF 0D 10 run .1 click 700 40 get Volume
expect 'Volume = 0.7[5-9]*' open midi BF 0D 10 run .1 midi BF 0D 62 run .1 click 700 40 click 700 40 get Volume
# a patch, as in the manual's picture
host open ctl '{"cmd":"patch","name":"lean in"}' midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1 shot target/check/twiny77.png
use Twin-Y77 Tw77; has_effects 1349 23 1316 197
