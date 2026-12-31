# What scripts/check.sh tries with this plug-in, with its functions
use Octa-Ob80 Oc80
# eight voices, through each filter
all8=(); for n in 24 2b 30 34 37 3c 40 43; do all8+=(midi 90 $n 64); done
host $all8 run 1 state
host set '4 Pole=1' set Noise=1 set 'Freq Mod Osc 1=1' set 'Freq Mod Depth=0.2' $all8 run 1
# knobs, buttons alone, and rows of which one is on; the lit one of OSC 2 goes out, a waveform's stays
expect 'Filter Frequency = 0.7*' open drag 806 172 -20 get 'Filter Frequency'
expect '4 Pole = 1.0000' open click 945 226 get '4 Pole'
expect 'Osc 2 = 1.0000' open click 828 226 get 'Osc 2'
expect 'Osc 2 = 0.0000' open click 862 226 get 'Osc 2'
expect 'Osc 1 Wave = 1.0000' open click 569 226 click 569 226 get 'Osc 1 Wave'
expect 'LFO Wave = 2.0000' open click 315 328 get 'LFO Wave'
expect 'Transpose = 2.0000' open click 187 576 get Transpose
expect 'Vibrato Wave = 0.0000' open click 71 526 click 71 526 get 'Vibrato Wave'
# two patches: the panel's knobs are those of the half it shows; the lit button of SPLIT and DOUBLE goes out, that of LOWER and UPPER stays
expect 'Upper Filter Frequency = 0.7*' open click 531 315 click 663 315 drag 806 172 -20 get 'Upper Filter Frequency'
expect 'Filter Frequency = 0.6000' open click 531 315 click 663 315 drag 806 172 -20 get 'Filter Frequency'
expect 'Keyboard = 2.0000' open click 531 315 click 565 315 get Keyboard
expect 'Keyboard = 0.0000' open click 565 315 click 565 315 get Keyboard
expect 'Panel Half = 1.0000' open click 663 315 click 663 315 get 'Panel Half'
expect 'Split Point = 31.0000' open drag 531 368 -20 get 'Split Point'
expect 'Levers Lower = 0.0000' open click 104 464 get 'Levers Lower'
host ctl '{"cmd":"set","values":{"keyboard":"Split","split":"F#3","u_cutoff":"1 kHz"}}' ctl '{"cmd":"get"}' > target/check/both.txt
for want in '"id":"split","max":96.0,"min":36.0,"name":"Split Point","text":"F#3"' '"name":"Upper Filter Frequency","text":"1.00 kHz"' '"name":"Filter Frequency","text":"523 Hz"'; do grep -qF "$want" target/check/both.txt && echo "ok   $want" || { echo "FAIL wanted $want"; exit 1; }; done
for mode in 0 1 2; do host set Keyboard=$mode set "Split Point=17" $all8 run 1; host set Keyboard=$mode set "Split Point=17" set "4 Pole=1" set Noise=1 set 'Upper 4 Pole=1' set 'Upper Noise=1' $all8 run 1; done
host set Keyboard=1 set 'Panel Half=1' set 'Upper Filter Frequency=.3' run .1 state
# a project from the version with one patch, over a synth that plays two
old=(load plugins/octaob80/before-halves.aupreset)
expect 'Keyboard = 0.0000' set Keyboard=2 set 'Panel Half=1' run .1 $old run .1 get Keyboard
expect 'Panel Half = 0.0000' set Keyboard=2 set 'Panel Half=1' run .1 $old run .1 get 'Panel Half'
expect 'Filter Frequency = 0.5100' $old run .1 get 'Filter Frequency'
# the bender: a whole step with NARROW, an octave without
bent '220-220 24[67]-24[67] 220-220 ' set Variation=0 set 'Osc 2=0' run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
bent '220-220 4[34]?-4[34]? ' set Variation=0 set 'Osc 2=0' set 'Bend Narrow=0' run .3 run .5 midi E0 7F 7F run .3 run .5
# CHORD takes the keys that are down, and one key then plays them all, until it is let go
held() { host "$@" run .3 | tail -1 | sed 's/.*rms \([^ ]*\).*/\1/'; }
keys=(open midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1 click 153 226 run .1 midi 80 30 0 midi 80 37 0 midi 80 40 0 run 3)
one=$(held $keys) three=$(held $keys midi 90 32 64)
(( one < 0.0001 && three > 0.01 )) && echo "ok   chord: $three, let go $one" || { echo "FAIL chord: $three, let go $one"; exit 1; }
host open hold 300 580 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey knob waits until it reaches the cutoff; a fader moves an envelope
expect 'Filter Frequency = 0.7*' open midi BF 15 10 run .1 midi BF 15 60 run .1 click 700 40 click 700 40 get 'Filter Frequency'
expect 'Filter Attack = 0.5*' open midi BF 05 00 run .1 midi BF 05 40 run .1 click 700 40 click 700 40 get 'Filter Attack'
# a patch, as in the manual's picture
host open ctl '{"cmd":"patch","name":"cold front"}' midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1 shot target/check/octaob80.png
host open ctl '{"cmd":"patch","name":"two weathers"}' click 663 315 midi 90 30 64 run .1 shot target/check/octaob80-double.png
use Octa-Ob80 Oc80; has_effects 1255 312 1227 157
