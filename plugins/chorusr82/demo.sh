# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# the three chords with the effect off, then with each of its settings
C=(); for n in 0 1 2 3; do C+=(set Chorus=$n feed $W/saws.wav run 5.1); done
host Chorus-R82 aufx:Ch82 $C wav $W/chorus.wav
keep $W/chorus.wav chorusr82-settings
