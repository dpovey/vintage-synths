# What scripts/check.sh tries with this plug-in, with its functions
use Organ-Vo66 Ov66
# all 49 keys at once with every drawbar out; the last one still adds its note
all49=(); for ((n = 48; n < 97; n++)); do all49+=(midi 90 $(printf %x $n) 64); done
host set "4'=8" set 'Mixture IV=8' set Reeds=8 $all49 run 1 state
last() { host $@ run 1 | sed -n 's/ cpu.*//p'; }
[[ $(last $all49) != $(last ${all49[1,-5]}) ]] && echo "ok   49 keys" || { echo "FAIL the 49th key is silent"; exit 1; }
# a key struck hard sounds as one struck softly
[[ $(last midi 90 3C 7F) == $(last midi 90 3C 01) ]] && echo "ok   no touch" || { echo "FAIL it feels how hard a key is struck"; exit 1; }
host open midi 90 30 64 midi 90 37 64 midi 90 40 64 shot target/check/organvo66.png
# drawbars, which come out downwards, the vibrato's rocker, and the small knobs
expect "4' = 4.0000" open drag 196 262 -48 get "4'"
expect "16' = 0.0000" open drag 92 262 -110 get "16'"
expect 'Reeds = 8.0000' open drag 392 216 110 get Reeds
expect 'Vibrato = 1.0000' open click 500 222 get Vibrato
expect 'Swell = 0.[0-6]*' open drag 760 206 90 get Swell
host open hold 320 464 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# the expression pedal is the swell pedal
host set "16'=0" midi 90 3C 64 midi B0 0B 00 run .5 run .5 | tail -1 | grep -q 'peak 0.0000' && echo "ok   pedal shuts" || { echo "FAIL the pedal doesn't shut it"; exit 1; }
use Organ-Vo66 Ov66; has_effects 1091 94 1236 258
