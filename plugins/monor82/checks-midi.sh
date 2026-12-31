# What scripts/check.sh tries with this plug-in, with its functions
use Mono-R82 Mo82
# a Launchkey MK4 encoder (channel 16, CC 21 as MK3; value 0x10) far from the cutoff: must wait; then crosses it
expect 'Cutoff = 0.6000'   open midi BF 15 10 run .1 click 600 40 get Cutoff
expect 'Cutoff = 0.7*'     open midi BF 15 10 run .1 midi BF 15 60 run .1 click 600 40 click 600 40 get Cutoff
# a Launchkey MK2 in Basic mode (channel 1): its first knob, CC 21, and its first slider, CC 41; and its ninth, CC 7, is not bound
expect 'Cutoff = 0.7*'     open midi B0 15 10 run .1 midi B0 15 60 run .1 click 600 40 click 600 40 get Cutoff
expect 'Volume = 0.8000'   open midi B0 07 7F run .1 midi B0 07 00 run .1 click 600 40 click 600 40 get Volume
# turned with the window closed: a project keeps what is heard, and one loaded over it ends it. It keeps what the host set afterwards, too
local d=target/check/closed; rm -rf $d; mkdir -p $d
turn=(midi B0 15 10 run .1 midi B0 15 60 run .1)
host save $d/before.aupreset $turn save $d/turned.aupreset set Cutoff=.3 run .1 save $d/set.aupreset > /dev/null
expect 'Cutoff = 0.7559' load $d/turned.aupreset get Cutoff
expect 'Cutoff = 0.3000' load $d/set.aupreset get Cutoff
expect 'Cutoff = 0.6000' $turn load $d/before.aupreset run .1 open click 600 40 click 600 40 get Cutoff
local note=(midi 90 30 64 run .5) heard loaded plain
heard=$(host $turn $note | tail -1 | sed 's/ cpu.*%//') loaded=$(host load $d/turned.aupreset run .1 run .1 $note | tail -1 | sed 's/ cpu.*%//') plain=$(host run .1 run .1 $note | tail -1 | sed 's/ cpu.*%//')
[[ $heard == $loaded && $heard != $plain ]] && echo "ok   a project saved with the window closed" || { echo "FAIL a project saved with the window closed: $heard, then $loaded"; exit 1; }
# learn: right-click the resonance slider, turn CC 74 on channel 1
expect 'Resonance = 0.75*'  open rclick 731 142 midi B0 4A 0E run .1 midi B0 4A 60 run .1 click 600 40 click 600 40 get Resonance
# the bender: sideways bends A3 by the range (2 semitones), up brings in vibrato, and it springs back, modulation to
# where the keyboard's wheel had it; bending alone adds no vibrato
bent '220-220 246-246 220-220 ' run .3 run .5 hold 92 547 60 -4 run .3 run .5 drop run .3 run .5
bent '20?-23? 220-220 ' run .3 hold 92 547 0 -40 run .3 run .5 drop run .3 run .5
bent '21?-22? 20?-23? 21?-22? ' midi B0 01 20 run .3 run .5 hold 92 547 0 -40 run .3 run .5 drop run .3 run .5
# reset all controllers brings the wheels back
bent '220-220 ' midi B0 01 7F midi E0 7F 7F run .1 midi B0 79 00 run .3 run .5
# the keyboard's pitch wheel still bends while the lever is pushed
bent '23?-26? 246-246 ' run .3 hold 92 547 0 -40 midi E0 7F 7F run .3 run .5 drop run .3 run .5
# a key on the panel's keyboard
host open hold 210 560 0 0 run .3 | grep -q 'peak 0.[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
host open midi 90 30 64 midi BF 15 10 run .1 rclick 731 142 shot target/check/learn.png
host open click 731 255 click 731 255 click 731 255 click 600 40 midi 90 2D 64 shot target/check/preset.png
