# What scripts/check.sh tries with this plug-in, with its functions
use Talk-E77 aumf:Tk77
voice=(feed demo/talke77-voice.wav); chord=(midi 90 30 64 midi 90 37 64 midi 90 3c 64 midi 90 40 64)
# it speaks when there are both a voice and keys, in stereo and in mono; a voice alone gives its consonants, made of noise
for SUB in aumf:Tk77 aumf1:Tk77 aumf11:Tk77; do
  through '*peak 0.[1-9]*' $voice $chord run 3
  through '*peak 0.0000 *' $voice set 'Noise Gate=1' run 3
  through '*peak 0.0000 *' $chord run .5
  through '*changed 0.000000[0-9]' $voice set 'Output Select=0' run .5 run 1
done
SUB=aumf:Tk77
host info | grep -E '^(latency 0|tail 0)'
host $voice $chord set Wave=1 set 'Pin 3=9' set 'Osc Pitch=0.3' run .5 state
# the second Audio Unit drones on its own, or speaks with the sound at its side; without one it is silent
host $chord set 'Output Select=2' set Wave=1 run 3 wav target/check/talke77_side.wav > /dev/null
for SUB in aufx:Ti77@1 aufx1:Ti77@1 aufx11:Ti77@1; do through '*peak 0.[1-9]*' $voice run 3; done
for SUB in aufx+:Ti77@1 aufx1+:Ti77@1 aufx11+:Ti77@1; do
  through '*peak 0.[1-9]*' $voice side target/check/talke77_side.wav set 'Osc Gate=1' set 'Noise Gate=1' run 2.5
  through '*peak 0.0000 *' $voice set 'Osc Gate=1' set 'Noise Gate=1' run 1
done
SUB=aumf:Tk77
# switches by the side they are clicked on, the rotary switch by its names, knobs; pins go in, come out and are dragged
expect 'Meter = 1.0000' open click 290 156 get Meter
expect 'Noise Gate = 0.0000' open click 575 156 click 505 156 get 'Noise Gate'
expect 'Osc Gate = 1.0000' open click 642 173 get 'Osc Gate'
expect 'Output Select = 0.0000' open click 1185 88 get 'Output Select'
expect 'Output Select = 2.0000' open click 1270 88 get 'Output Select'
expect 'Stuffing Release = 0.0000' open click 1010 114 get 'Stuffing Release'
expect 'Speech Level = 0.8*' open drag 126 88 -20 get 'Speech Level'
expect 'Level 16 = 0.5*' open drag 775 444 20 get 'Level 16'
expect 'Pin 1 = 4.0000' open click 896 334 get 'Pin 1'
expect 'Pin 1 = 0.0000' open click 896 297 get 'Pin 1'
expect 'Pin 1 = 0.0000' open pull 896 297 3 2 get 'Pin 1'   # a hand that shakes doesn't put it back
expect 'Pin 2 = 6.0000' open pull 909 310 0 50 get 'Pin 2'
host open $voice hold 300 640 0 0 run 2 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey fader waits until it reaches the band's level
expect 'Level 1 = 0.7000' open midi BF 05 20 run .1 click 700 20 get 'Level 1'
expect 'Level 1 = 0.7*' open midi BF 05 20 run .1 midi BF 05 60 run .1 click 700 20 click 700 20 get 'Level 1'
host open $voice $chord run 2.55 shot target/check/talke77.png
use Talk-E77 aumf:Tk77; has_effects 406 215 1208 411
use Talk-E77 aufx:Ti77@1; has_effects
