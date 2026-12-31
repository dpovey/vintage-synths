# What scripts/check.sh tries with this plug-in, with its functions
use Digi-Y83 Dg83
# sixteen voices, as the original computes them and clean
all16=(); for n in 24 28 2b 30 34 37 3c 40 43 48 4c 4f 54 58 5b 60; do all16+=(midi 90 $n 64); done
host $all16 run 1 state
host set Sound=1 $all16 run 1
# the 32 buttons play the synth's own voices; EDIT gives them the functions printed above them, and the slider sets the value
expect 'Algorithm = 6.0000' open click 723 166 get Algorithm
expect 'OP1 Rate 2 = 50.0000' open click 265 232 click 799 232 click 799 232 drag 134 162 38 get 'OP1 Rate 2'
expect 'OP2 Amp Sens = 1.0000' open click 265 232 click 379 166 click 1217 166 click 217 232 get 'OP2 Amp Sens'
expect 'Poly/Mono = 1.0000' open click 379 232 click 685 166 click 217 232 get 'Poly/Mono'
# a voice stored in the cartridge's second place is still there after another one was played; without a cartridge there is nothing
expect 'Algorithm = 6.0000' open click 723 166 click 265 166 click 685 166 click 303 232 click 647 166 click 341 232 click 685 166 get Algorithm
expect 'Algorithm = 0.0000' open click 341 232 click 685 166 get Algorithm
# COMPARE brings the stored voice back for a while; the next button goes on from the edited one, and another voice replaces both
edit=(click 723 166 click 265 232 click 1027 232 click 179 232 run .1 click 179 232 run .1)
expect 'OP1 Output = 97.0000' open $edit get 'OP1 Output'
expect 'OP1 Output = 99.0000' open $edit click 265 232 run .1 get 'OP1 Output'
expect 'OP1 Output = 96.0000' open $edit click 265 232 run .1 click 179 232 run .1 get 'OP1 Output'
expect 'Algorithm = 4.0000' open $edit click 265 232 run .1 click 514 234 click 100 95 run .1 click 379 232 run .1 get Algorithm
# a file with a wrong end is refused and says why
host ctlbad '{"cmd":"load","file":"f0430900200000"}' | grep -q '"ok":false' && echo "ok   a broken file is refused" || { echo "FAIL a broken file was taken"; exit 1; }
# the pitch wheel, and the pressure of the keys, which the host's wrapper sends as something else
bent '220-220 24[67]-24[67] 220-220 ' run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
bent '220-220 2[01]?-2[23]? 220-220 ' run .3 run .5 midi D0 7F 00 run .3 run .5 midi D0 00 00 run .3 run .5
host open hold 300 420 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# the drawer makes the window taller, and its boxes work
expect 'OP1 Coarse = 1[0-9].0000' open click 1288 251 run .1 drag 85 711 -60 get 'OP1 Coarse'
host open click 647 166 midi 90 30 64 midi 90 37 64 midi 90 40 64 shot target/check/digiy83_folded.png click 1288 251 run .1 shot target/check/digiy83.png
use Digi-Y83 Dg83; has_effects 1288 219 1236 155
