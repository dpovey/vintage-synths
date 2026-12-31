# What scripts/check.sh tries with this plug-in, with its functions
use Wire-Om75 Wi75
# the heaviest: eight players, every tone and every speaker
host set Tutti=1 set Springs=1 set Gong=1 set Palme=1 set Valves=0.5 set Players=7 midi 90 3C 64 run 1 state
host open midi 90 45 64 run .3 shot target/check/wireom75.png
expect 'Creux = 1.0000' open click 91 95 get Creux
expect 'Springs = 1.0000' open click 575 320 get Springs
expect 'Keys Play = 1.0000' open click 90 304 get 'Keys Play'
expect 'Ring Volume = 1.0000' open click 214 550 get 'Ring Volume'
expect 'Breath = 0.3*' open drag 210 154 -60 get Breath
expect 'Intensity = 0.[2-6]*' open drag 76 560 -60 get Intensity
# the ring: where the mouse is gives the pitch, and how high it is the volume; it stays where it was let go, and is silent
near() { awk -v x="$2" -v lo="$3" -v hi="$4" 'BEGIN { exit !(x >= lo && x <= hi) }' && echo "ok   $1: $2" || { echo "FAIL $1: $2, not $3 to $4"; exit 1; }; }
heard() { sed -n 's/^run 0.20 s: peak [0-9.]* rms \([0-9.]*\).* pitch \([0-9.]*\) to.*/\'$1'/p' <<< $got; }
got=$(host open hold 843 380 0 0 run .3 run .2 hold 1000 380 0 0 run .3 run .2 hold 1000 455 0 0 run .3 run .2 drop run .5 run .2)
hz=($(heard 2)) rms=($(heard 1))
near 'ring in the middle' $hz[1] 253 255.5; near 'ring to the right' $hz[2] 480 500; near 'a finger low on the strip' $rms[3] 0.00001 $((rms[2] / 10)); near 'let go' $rms[4] 0 0.0001
# a trackpad's pressure in place of the height, while the host has such events; without them the height goes on giving the volume
got=$(host open set 'Ring Volume=1' hold 843 380 0 0 run .3 run .2 force 1 .5 run .3 run .2 force 2 1 run .3 run .2 force 0 0 run .3 run .2 drop)
rms=($(heard 1))
near 'no pressure known: the height' $rms[1] 0.02 1; near 'pressed deeply' $rms[3] $((rms[2] * 4)) 1; near 'not pressed' $rms[4] 0 0.0001
# HAND: a key is silent until the wheel, breath, pressure or a pedal gives it a volume
got=$(host set Mode=1 midi 90 45 64 run .2 midi B0 01 7F run .3 run .2 midi B0 01 00 run .3 run .2 midi B0 02 7F run .3 run .2 midi B0 02 00 midi D0 7F 00 run .3 run .2)
rms=($(heard 1))
near 'a key alone' $rms[1] 0 0; near 'wheel' $rms[2] 0.02 1; near 'wheel down' $rms[3] 0 0.0001; near 'breath' $rms[4] 0.02 1; near 'pressure' $rms[5] 0.02 1
bent '220-220 23[23]-23[34] 220-220 ' run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
expect 'Intensity = 0.0000' open midi BF 05 40 run .1 click 700 20 get Intensity
use Wire-Om75 Wi75; has_effects 1265 22 1267 198
