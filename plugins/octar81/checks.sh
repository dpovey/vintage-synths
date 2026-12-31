# What scripts/check.sh tries with this plug-in, with its functions
use Octa-R81 Oc81
# eight voices with everything that moves another thing on, through each slope
all8=(); for n in 24 2b 30 34 37 3c 40 43; do all8+=(midi 90 $n 64); done
host $all8 run 1 state
host set Sync=1 set 'Cross Mod=1' set 'VCO LFO Mod=1' set 'VCF Resonance=1' set 'VCF LFO Mod=1' set 'VCF Slope=1' $all8 run 1
# sliders, knobs, switches, and rows of coloured buttons: the lit one of ARPEGGIO MODE goes out, that of ASSIGN MODE stays
expect 'VCF Cutoff = 0.[89]*' open drag 969 206 -20 get 'VCF Cutoff'
expect 'VCO-1 Range = 2.0000' open drag 533 214 -40 get 'VCO-1 Range'
expect 'VCO-2 Range = 2[0-9].0000' open drag 718 214 -50 get 'VCO-2 Range'
expect 'Sync = 1.0000' open click 644 226 get Sync
expect 'Arpeggio = 1.0000' open click 237 368 get Arpeggio
expect 'Arpeggio = 0.0000' open click 237 368 click 237 368 get Arpeggio
expect 'Assign Mode = 0.0000' open click 427 368 click 427 368 get 'Assign Mode'
expect 'LFO Mod = 1.0000' open click 226 452 get 'LFO Mod'
# two patches: the panel's controls are those of the half that PANEL MODE shows
expect 'Upper VCF Cutoff = 0.[89]*' open click 629 368 click 761 368 drag 969 206 -20 get 'Upper VCF Cutoff'
expect 'VCF Cutoff = 0.6000' open click 629 368 click 761 368 drag 969 206 -20 get 'VCF Cutoff'
expect 'Key Mode = 1.0000' open click 659 368 get 'Key Mode'
expect 'Split Point = 31.0000' open drag 812 368 -20 get 'Split Point'
for mode in 0 1 2; do host set "Key Mode=$mode" set 'Split Point=48' $all8 run 1; host set "Key Mode=$mode" set 'Split Point=48' set 'Upper Assign Mode=1' set Arpeggio=3 set 'Arpeggio Range=3' $all8 run 1; done
# the bender: a whole step, and an octave with the slider up. Each voice is a cent or two out
pure=(set 'Source Mix=0' set 'VCO-1 Wave=0')
bent '2[12][90]-2[12][90] 24[5-8]-24[5-8] 2[12][90]-2[12][90] ' $pure run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
bent '2[12][90]-2[12][90] 4[34]?-4[34]? ' $pure set 'Bend VCO=1' run .3 run .5 midi E0 7F 7F run .3 run .5
host open hold 400 580 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a patch, as in the manual's picture, and one of two
host open ctl '{"cmd":"patch","name":"brass buttons"}' midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1 shot target/check/octar81.png
host open ctl '{"cmd":"patch","name":"pier and promenade"}' click 761 368 midi 90 24 64 midi 90 40 64 run .1 shot target/check/octar81-split.png
