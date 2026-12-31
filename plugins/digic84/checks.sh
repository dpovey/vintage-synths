# What scripts/check.sh tries with this plug-in, with its functions
use Digi-C84 Dg84
# eight keys of one line as the original has them, and four of two lines clean
keys=(); for n in 24 30 37 3c 40 43 48 4c; do keys+=(midi 90 $n 64); done
host $keys run 1 state
host set "Line Select=2" set Clean=1 $keys run 1
expect 'Line Select = 2.0000' open click 399 276 get 'Line Select'
expect 'Solo = 1.0000' open click 168 90 get Solo
expect 'DCW1 Level 1 = [1-7]?.0000' open drag 825 175 40 get 'DCW1 Level 1'
# a file with a wrong end is refused and says why
host ctlbad '{"cmd":"load","file":"f04400007020600000f7"}' | grep -q '"ok":false' && echo "ok   a broken file is refused" || { echo "FAIL a broken file was taken"; exit 1; }
bent '220-220 24[67]-24[67] 220-220 ' run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
host open hold 420 560 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
host open ctl '{"cmd":"patch","name":"slow aurora"}' midi 90 30 64 midi 90 37 64 midi 90 40 64 run 1 shot target/check/digic84.png
use Digi-C84 Dg84; has_effects 475 158 1274 383
