# What scripts/check.sh tries with this plug-in, with its functions
use Organ-H55 Oh55
# all 73 keys at once with every drawbar out; the last one still adds its note
all=(); for ((n = 24; n < 97; n++)); do all+=(midi 90 $(printf %x $n) 64); done
out=(set "4'=8" set "2 2/3'=8" set "2'=8" set "1 3/5'=8" set "1 1/3'=8" set "1'=8" set Cabinet=0)
last() { host $out "$@" run 1 | sed -n 's/ cpu.*//p'; }
[[ $(last $all) != $(last ${all[1,-4]}) ]] && echo "ok   73 keys" || { echo "FAIL the 73rd key is silent"; exit 1; }
# no lower than the pedals
host midi 90 17 64 run .5 | grep -q 'peak 0.0000' && echo "ok   nothing below the pedals" || { echo "FAIL key 23 sounds"; exit 1; }
# the mod wheel turns the rotor fast, and CABINET takes it away
[[ $(host midi 90 3C 64 run 3) != $(host midi B0 01 7F midi 90 3C 64 run 3) ]] && echo "ok   mod wheel" || { echo "FAIL the mod wheel doesn't reach the rotor"; exit 1; }
host open midi 90 30 64 midi 90 37 64 midi 90 40 64 shot target/check/organh55.png
# drawbars, which come out downwards, a tablet, a switch with places, and the small knobs
expect "8' = 4.0000" open drag 222 262 -48 get "8'"
expect "4' = 8.0000" open drag 257 166 110 get "4'"
expect "Pedal 16' = 0.0000" open drag 68 262 -110 get "Pedal 16'"
expect 'Percussion = 1.0000' open click 490 222 get Percussion
expect 'Vibrato = 0.0000' open click 703 220 get Vibrato
expect 'Rotor = 2.0000' open click 1095 220 get Rotor
expect 'Expression Pedal = 0.[0-4]*' open drag 1126 238 90 get 'Expression Pedal'
host open hold 700 464 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
use Organ-H55 Oh55; has_effects 1091 94 1236 258
