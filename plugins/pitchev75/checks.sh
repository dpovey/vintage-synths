# What scripts/check.sh tries with this plug-in, with its functions
use Pitch-Ev75 aufx:Pi75
# LINE out, the sound goes through unchanged and has no tail; in, it is wide, also from mono, and ends after its input
for SUB in aufx:Pi75 aufx1:Pi75 aufx11:Pi75; do
  through '*changed 0.0000000' tone 440 .3 run .5 set Line=0 run .5 run .5
  through '*changed 0.[1-9]*' tone 440 .3 run .5 run 1
  through '*peak 0.0000 *' set 'Left Feedback=0.7' tone 440 .3 run .5 tone 0 0 run 5 run .5
done
for SUB in aufx:Pi75 aufx1:Pi75; do through '*L-R 0.*[1-9]* cpu*' tone 440 .3 run .5 run 1; done
SUB=aufx:Pi75
tail_is() { local want="$1"; shift; local got=$(host "$@" run .1 info | grep '^tail'); [[ $got == "tail "${~want}" s" ]] && echo "ok   $got" || { echo "FAIL wanted a tail of $want, got $got"; exit 1; }; }
tail_is 0.000 set Line=0
tail_is '<1000->.*' set 'Left Feedback=1'
tail_told '0.*' '<1000->.*' 'Left Feedback=1'
# an octave up and down in both sounds, and linked the right does as the left
only=(set Dry=0 set 'Right Pitch Select=0' tone 400 .3)
for n in 0 1; do
  # (at 1975's splice an octave down is so quiet for a moment that the host counts the converter's steps as pitch)
  high=('*' '20?.? Hz*')
  through '*L-R 0.0000 *pitch (7[89]|80)?.? to 80?.? Hz*' $only set Sound=$n set Link=1 set 'Left Pitch Select=8' run .5 run .3
  through '*L-R 0.0000 *pitch (19|20)?.? to '"${high[n+1]}" $only set Sound=$n set Link=1 set 'Left Pitch Select=2' run .5 run .3
done
# far past 100 % it stays within what the converter lets through
through '*peak [1-3].*' set 'Left Feedback=1' set 'Right Feedback=1' set 'Left Input Level=1' tone 440 .9 run 3 tone 0 0 run 3 run 1
host set 'Left Feedback=0.76' set 'Right Added Delay=9' set 'Left Pitch Select=4' tone 440 .3 run .1 state
# the delays add up and 0 clears them; the pitches, where pushing the lit one goes back to MAN; the switches; the knobs
expect 'Left Added Delay = 10.0000' open click 160 150 click 244 150 get 'Left Added Delay'
expect 'Right Added Delay = 0.0000' open click 160 330 click 76 330 get 'Right Added Delay'
expect 'Left Pitch Select = 8.0000' open click 711 150 get 'Left Pitch Select'
expect 'Right Pitch Select = 0.0000' open click 396 330 click 396 330 get 'Right Pitch Select'
expect 'Line = 0.0000' open click 350 406 get Line
expect 'Sound = 1.0000' open click 502 406 get Sound
expect 'Sound = 0.0000' open click 502 406 click 457 406 get Sound
expect 'Link = 1.0000' open click 610 406 get Link
expect 'Left Manual Pitch = 0.6*' open set 'Left Manual Pitch=0.5' drag 520 62 -20 get 'Left Manual Pitch'
expect 'Right Feedback = 0.5*' open drag 208 242 -100 get 'Right Feedback'
expect 'Wet = 0.[0-3]*' open drag 836 408 80 get Wet
host open set 'Left Feedback=0.76' set 'Right Feedback=0.8' set Link=1 tone 440 .3 run 1 shot target/check/pitchev75.png
