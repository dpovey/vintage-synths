# What scripts/check.sh tries with this plug-in, with its functions
use Table-P82 Ta82
# eight voices with both oscillators, in each sound
all8=(set 'A VCF Emphasis=40' set 'A Env 1 > Waves=40'); for n in 24 2b 30 34 37 3c 40 43; do all8+=(midi 90 $n 64); done
host $all8 run 1 state
host set Sound=1 $all8 run 1
# the digits set what the cursor is on: KEYB. and the arrows move it, and a number of two digits builds up
expect 'KEYB = 3.0000' open click 1159 238 click 1007 253 get KEYB
expect 'Wavetable = 12.0000' open click 1007 293 click 943 253 click 975 253 get Wavetable
expect 'A KL = 7.0000' open click 1115 180 click 1007 293 click 1007 293 click 1007 293 click 1007 293 click 1007 293 click 943 173 get 'A KL'
# a program's number has two digits and loads it; the cursor is there from the start
expect 'KEYB = 2.0000' open click 975 293 click 975 253 run .2 get KEYB
# GROUP turns the knobs to the other group, and DATAT. copies
expect 'B VCF Cutoff = [2-5]?.0000' open click 1072 238 run .1 drag 520 121 40 get 'B VCF Cutoff'
expect 'A VCF Cutoff = 63.0000' open click 1072 238 run .1 drag 520 121 40 get 'A VCF Cutoff'
expect 'B VCF Cutoff = 20.0000' open set 'A VCF Cutoff=20' run .1 click 1115 238 click 943 213 run .1 get 'B VCF Cutoff'
expect 'A LFO Wave = 3.0000' open click 200 121 get 'A LFO Wave'
expect 'Run = 1.0000' open click 1246 238 get Run
# the arpeggio keeps the order in which the keys were pressed; the triangle is the wave whose pitch is easy to measure
local C='13[01]-13[01] ' E='16[45]-16[45] ' G='19[56]-19[56] '
steps "$C$G$E$C" 4 set SEQM=1 set Run=1 set Clock=5 set 'A Release 2=14' set 'A Waves Osc=60' midi 90 30 64 midi 90 37 64 midi 90 34 64
bent '2[12][90]-220 24[67]-24[67] 2[12][90]-220 ' set 'A Waves Osc=60' run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
host open hold 300 480 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey knob waits until it reaches the cutoff
expect 'A VCF Cutoff = [45]?.0000' open midi BF 15 7F run .1 midi BF 15 60 run .1 click 700 40 click 700 40 get 'A VCF Cutoff'
# the drawer makes the window taller, and its boxes work
expect 'SEMIT 2 = [1-9]*' open click 1202 238 run .1 drag 789 642 -40 get 'SEMIT 2'
host open ctl '{"cmd":"patch","name":"long dawn"}' midi 90 30 64 midi 90 37 64 midi 90 40 64 run 2 shot target/check/tablep82_folded.png click 1202 238 run .5 shot target/check/tablep82.png
use Table-P82 Ta82; has_effects 1380 24 1317 201
