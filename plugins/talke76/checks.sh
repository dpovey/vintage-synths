# What scripts/check.sh tries with this plug-in, with its functions
use Talk-E76 aumf:Tk76
voice=(feed demo/talke77-voice.wav); chord=(midi 90 30 64 midi 90 37 64 midi 90 3c 64 midi 90 40 64)
# it speaks when there are both a voice and keys, in stereo and in mono; the mixer can let the voice through alone
for SUB in aumf:Tk76 aumf1:Tk76 aumf11:Tk76; do
  through '*peak 0.[1-9]*' $voice $chord run 3
  through '*peak 0.000[0-9] *' $voice set 'Noise Gate=1' run 3   # with the squelch, 70 dB down
  through '*peak 0.000[0-9] *' $chord set 'Noise Gate=1' run .5
  through '*changed 0.000000[0-9]' $voice set 'Mix Vocoder=0' set 'Mix Speech=0.7' run .5 run 1
done
SUB=aumf:Tk76
host info | grep -E '^(latency 0|tail 0)'
host $voice $chord set 'Osc 1 Wave=1' set 'Pins 3=9' set Shifter=1 set Shift=0.42 run .5 state
# the second Audio Unit drones on its own, or speaks with the sound at its side; without one it is silent
host $chord set 'Mix Vocoder=0' set 'Mix Excitation=0.7' run 3 wav target/check/talke76_side.wav > /dev/null
for SUB in aufx:Ti76@1 aufx1:Ti76@1 aufx11:Ti76@1; do through '*peak 0.[1-9]*' $voice run 3; done
for SUB in aufx+:Ti76@1 aufx1+:Ti76@1 aufx11+:Ti76@1; do
  through '*peak 0.[1-9]*' $voice side target/check/talke76_side.wav set 'Osc 1 Gate=1' set 'Noise Gate=1' run 2.5
  through '*peak 0.000[0-9] *' $voice set 'Osc 1 Gate=1' set 'Noise Gate=1' run 1
done
SUB=aumf:Tk76
# levers by the side they are clicked on, the shifter's place by its letters, knobs; pins go in and come out, several to a column
expect 'Freeze = 0.0000' open click 350 122 get Freeze
expect 'Osc 1 Gate = 1.0000' open click 645 341 get 'Osc 1 Gate'
expect 'Osc 2 Wave = 1.0000' open click 730 370 get 'Osc 2 Wave'
expect 'Noise Gate = 0.0000' open click 1036 374 get 'Noise Gate'
expect 'Shifter = 1.0000' open click 640 508 get Shifter
expect 'Shifter Position = 0.0000' open click 1155 398 get 'Shifter Position'
expect 'Shifter Position = 3.0000' open click 1197 398 get 'Shifter Position'
expect 'Speech Level = 0.8*' open drag 110 62 -20 get 'Speech Level'
expect 'Level 22 = 0.4*' open drag 1366 584 40 get 'Level 22'
expect 'Pins 1 = 5.0000' open click 155 222 get 'Pins 1'
expect 'Pins 1 = 0.0000' open click 155 200 get 'Pins 1'
expect 'Pins 1 = 1.0000' open click 155 222 click 155 222 get 'Pins 1'
expect 'Pins 22 = 2097153.0000' open click 386 200 get 'Pins 22'
host open $voice hold 300 800 0 0 run 2 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
host open $voice $chord run 2.55 shot target/check/talke76.png
use Talk-E76 aumf:Tk76; has_effects 335 78 1320 247
use Talk-E76 aufx:Ti76@1; has_effects
