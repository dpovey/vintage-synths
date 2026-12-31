# What scripts/check.sh tries with this plug-in, with its functions
use Poly-R82 Po82
# six voices with the chorus, which is on by default
host midi 90 30 64 midi 90 34 64 midi 90 37 64 midi 90 3B 64 midi 90 3E 64 midi 90 41 64 run 1 state
host open midi 90 30 64 midi 90 37 64 midi 90 40 64 shot target/check/polyr82.png
expect 'VCF Freq = 0.8*'  open drag 659 207 -18 get 'VCF Freq'
expect 'PWM Mode = 2.0000' open click 426 234 get 'PWM Mode'
expect 'Octave Transpose = 2.0000' open click 225 444 get 'Octave Transpose'
# the chorus buttons: I is on; II joins it; I goes; OFF
expect 'Chorus = 3.0000'  open click 1062 215 get Chorus
expect 'Chorus = 2.0000'  open click 1062 215 click 1043 215 get Chorus
expect 'Chorus = 0.0000'  open click 1062 215 click 1023 215 get Chorus
expect 'Chorus = 1.0000'  open click 1043 124 get Chorus   # its title is not a button
# the LFO pad is on only while it is pressed: a wide, fast vibrato, with the trigger switch at manual and no chorus
vib=(click 1023 215 click 326 223 drag 374 250 -60)
bent '220-220 1??-2[3-9]? 220-220 ' $vib run .3 run .5 hold 150 446 0 0 run .3 run .5 drop run .3 run .5
# the bender, with the DCO slider at 6 and no chorus: up a tone and more, and back
bent '220-220 247-247 220-220 ' click 1023 215 run .3 run .5 hold 169 508 60 0 run .3 run .5 drop run .3 run .5
host open hold 370 522 0 0 run .3 | grep -q 'peak 0.[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# the arrow beside the display: Init, then the first preset
expect 'VCF Env = 0.[1-9]*' open click 1296 192 click 1296 192 click 600 40 get 'VCF Env'
use Poly-R82 Po82; has_effects 1199 271 1000 159
