# What scripts/check.sh tries with this plug-in, with its functions
use Duo-A78 Du78
# two notes held: the low one from oscillator 1, the high one from oscillator 2
host set 'Mixer VCO 2=0.9' midi 90 30 64 midi 90 37 64 run 1 state
host open midi 90 30 64 midi 90 37 64 shot target/check/duoa78.png
expect 'VCF Frequency = 0.[67]*' open drag 772 100 -20 get 'VCF Frequency'
# switches: by the lower label, by the upper one, and a middle position without a label
expect 'Mixer Source 1 = 1.0000' open click 770 438 get 'Mixer Source 1'
expect 'Mixer Source 1 = 0.0000' open click 770 438 click 770 378 get 'Mixer Source 1'
expect 'Sync = 1.0000' open click 514 118 get Sync
expect 'Transpose = 2.0000' open click 128 326 get Transpose
expect 'Transpose = 1.0000' open click 128 326 click 128 296 get Transpose
# the pads: flat, vibrato and sharp for as long as they are pressed, harder towards the front
bent '220-220 16[4-9]-16[4-9] 220-220 ' run .3 run .5 hold 51 439 0 0 run .3 run .5 drop run .3 run .5
bent '220-220 29[0-4]-29[0-4] 220-220 ' run .3 run .5 hold 145 439 0 0 run .3 run .5 drop run .3 run .5
bent '220-220 20?-23? 220-220 ' run .3 run .5 hold 98 439 0 0 run .3 run .5 drop run .3 run .5
host open hold 210 640 0 0 run .3 | grep -q 'peak 0.[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey knob waits until it reaches the slider
expect 'VCF Frequency = 0.5500' open midi BF 15 10 run .1 click 600 505 get 'VCF Frequency'
expect 'VCF Frequency = 0.7*' open midi BF 15 10 run .1 midi BF 15 60 run .1 click 600 505 click 600 505 get 'VCF Frequency'
# the arrow beside the display: Init, then the first preset
host open click 405 526 click 405 526 click 600 505 shot target/check/duoa78_preset.png
expect 'VCF Frequency = 0.3600' open click 405 526 click 405 526 click 600 505 get 'VCF Frequency'
use Duo-A78 Du78; has_effects 632 522 1205 171
