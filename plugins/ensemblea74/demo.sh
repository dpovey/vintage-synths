# This plug-in's demos: scripts/effect_demos.sh has the functions and the common sounds
# the three chords of String-A74 without its own ensemble, and those of the saws, each with the effect off and on
C=(); for s in strings saws; do for n in 0 1; do C+=(set Modulation=$n feed $W/$s.wav run 5.1); done; done
host Ensemble-A74 aufx:En74 $C wav $W/ensemble.wav
keep $W/ensemble.wav ensemblea74-off-on
