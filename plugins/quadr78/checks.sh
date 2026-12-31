# What scripts/check.sh tries with this plug-in, with its functions
use Quad-R78 Qu78
# four voices with the ensemble
host set Ensemble=1 midi 90 30 64 midi 90 37 64 midi 90 3C 64 midi 90 40 64 run 1 state
host open midi 90 30 64 midi 90 34 64 midi 90 39 64 shot target/check/quadr78.png
expect 'LPF Cutoff = 0.[89]*' open drag 874 199 -20 get 'LPF Cutoff'
expect 'LFO Wave = 2.0000' open click 467 212 get 'LFO Wave'
expect 'VCO Wave = 0.0000' open click 703 198 get 'VCO Wave'
expect 'Noise = 1.0000' open click 785 226 get Noise
expect 'Bender VCF = 0.0000' open click 117 401 get 'Bender VCF'
# the buttons: one mode at a time; ensemble and hold by themselves
expect 'Mode = 4.0000' open click 230 583 click 326 583 get Mode
expect 'Ensemble = 1.0000' open click 166 583 get Ensemble
expect 'Hold = 1.0000' open click 446 583 click 446 583 click 446 583 get Hold
# the lever bends by the amount set above it, and springs back; switched to the LFO it brings in vibrato instead
bent '219-219 246-246 219-219 ' run .3 run .5 hold 159 488 60 0 run .3 run .5 drop run .3 run .5
bent '219-219 210-229 219-219 ' set 'Bender VCO=0' run .3 run .5 hold 159 488 60 0 run .3 run .5 drop run .3 run .5
host open hold 300 500 0 0 run .3 | grep -q 'peak 0.[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# the arpeggio in the song's sixteenths: up through the octaves; held, it goes on
arp=(set 'VCA Release=0' set 'Arpeggio Clock=0' set 'Ext Clock=3' set Mode=0)
C='13[01]-13[01] ' E='16[45]-16[45] ' G='19[56]-19[56] '
steps "$C$E${G}26[12]-26[12] 3[23][0-9]-3[23][0-9] " 5 $arp midi 90 30 64 midi 90 34 64 midi 90 37 64
steps "$C$E${G}26[12]-26[12] " 4 $arp set Hold=1 play 0 midi 90 30 64 midi 90 34 64 midi 90 37 64 midi 80 30 0 midi 80 34 0 midi 80 37 0
# the arrow beside the display: Init, then the first preset
expect 'LPF Cutoff = 0.1090' open click 941 581 click 941 581 click 700 40 get 'LPF Cutoff'
use Quad-R78 Qu78; has_effects 1253 581 1216 159
