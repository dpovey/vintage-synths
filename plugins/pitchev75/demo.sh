# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# Pitch-Ev75: an arpeggio of two chords from Poly-S78, dry, with the shimmer in the clean sound, and in the old one. Knobs from the middle turn as the cube root
arp() { local c n; for c in 39:3c:40:45:48:4c:51:4c:48:45:40:3c 35:39:3c:41:45:48:4d:48:45:41:3c:39; do for n in ${(s.:.)c} ${(s.:.)c}; do print -r -- midi 90 $n 60 run .06 midi 80 $n 0 run .04; done; done; }
pluck='{"cmd":"patch","name":"Small Saws","values":{"b_fine":0.02,"b_freq":0,"cutoff":0.5,"resonance":0.2,"env_amt":0.45,"attack":0,"decay":0.35,"sustain":0,"release":0.3,"vintage":0,"spread":0,"volume":1}}'
host Poly-S78 Po78 ctl $pluck run .1 ${=$(arp)} run .5 wav $W/arp.wav
loop=(set 'Left Manual Pitch=0.4321' set 'Right Manual Pitch=0.6134' set 'Left Added Delay=12' set 'Right Added Delay=8' set 'Right Fine Delay=0.6667' set Dry=0.6 set Wet=1)
host Pitch-Ev75 aufx:Pi75 set Line=0 feed $W/arp.wav run 6 set Line=1 set Sound=1 $loop set 'Left Feedback=0.7636' set 'Right Feedback=0.8' feed $W/arp.wav run 8 \
  set Line=0 run .1 set Line=1 set Sound=0 set 'Left Feedback=0.7' set 'Right Feedback=0.7636' feed $W/arp.wav run 8 wav $W/shimmer.wav
keep $W/shimmer.wav pitchev75-shimmer
# the plucked string of target/sounds: dry, as the plug-in opens, a fifth up in both sounds, and fifths on fifths
fifth=(set Link=1 set 'Left Pitch Select=7' set Dry=0.8 set Wet=0.6)
host Pitch-Ev75 aufx:Pi75 set Line=0 feed target/sounds/guitar.wav run 6.6 set Line=1 feed target/sounds/guitar.wav run 6.6 $fifth feed target/sounds/guitar.wav run 6.6 \
  set Sound=1 feed target/sounds/guitar.wav run 6.6 set Link=0 set 'Right Pitch Select=7' set 'Left Added Delay=12' set 'Right Added Delay=14' set 'Left Feedback=0.6' \
  set 'Right Feedback=0.6' feed target/sounds/guitar.wav run 8 wav $W/pitches.wav
keep $W/pitches.wav pitchev75-settings
