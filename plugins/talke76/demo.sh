# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Talk-E76: two chords of Quad-R78 through its insert; then one chord without the frequency shifter, and moved by 87 Hz before the bands, then after them
host Quad-R78 Qu78 ctl '{"cmd":"patch","name":"Strings"}' run .1 midi 90 30 60 midi 90 37 60 midi 90 40 60 midi 90 43 60 run 3.4 \
  midi 80 30 0 midi 80 37 0 midi 80 40 0 midi 80 43 0 midi 90 35 60 midi 90 3c 60 midi 90 41 60 midi 90 45 60 run 3.4 wav $W/strings76.wav
host Talk-E76 aufx+:Ti76@1 ctl '{"cmd":"patch","name":"Through the Wall"}' set 'Noise Gate=2' set 'FX Reverb=1' set Volume=0.58 feed demo/talke77-voice.wav side $W/strings76.wav run 7 wav $W/insert76.wav
keep $W/insert76.wav talke76-insert
host Talk-E76 aumf:Tk76 set Volume=0.52 feed demo/talke77-voice.wav midi 90 30 60 midi 90 37 60 midi 90 3c 60 midi 90 40 60 run 4 set Shift=0.543 set 'Shifter Position=1' set Shifter=1 run 4 set 'Shifter Position=2' run 4 wav $W/shifter76.wav
keep $W/shifter76.wav talke76-shifter
