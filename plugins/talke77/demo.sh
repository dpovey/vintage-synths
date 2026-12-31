# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Talk-E77: the answer in the theme, and Quad-R78's chords speaking through the insert. Its patches are a reel of scripts/demo.py
python3 scripts/demo.py $W patches/talke77/songs/doctor-who-answer.json > /dev/null
keep $W/talke77-doctor-who-answer.wav talke77-answer
host Quad-R78 Qu78 ctl '{"cmd":"patch","name":"Vortex Chords"}' run .1 midi 90 34 60 midi 90 37 60 midi 90 3b 60 midi 90 40 60 run 3.4 \
  midi 80 34 0 midi 80 37 0 midi 80 3b 0 midi 80 40 0 midi 90 32 60 midi 90 36 60 midi 90 39 60 midi 90 3e 60 run 3.4 wav $W/quad.wav
host Talk-E77 aufx+:Ti77@1 ctl '{"cmd":"patch","name":"Borrowed Voice"}' set 'Noise Gate=0' set 'FX Reverb=1' feed demo/talke77-voice.wav side $W/quad.wav run 7 wav $W/insert.wav
keep $W/insert.wav talke77-insert
