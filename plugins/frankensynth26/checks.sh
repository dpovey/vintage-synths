# What scripts/check.sh tries with this plug-in, with its functions
use Frankensynth-26 Fr26
all8=(); for n in 24 2b 30 34 37 3c 40 43; do all8+=(midi 90 $n 64); done
host $all8 run 1 state
# the heaviest parts, with the filter moved by an oscillator, on eight voices
heavy=(set 'Osc 1 Part=5' set 'Osc 2 Part=5' set 'Osc 1 Sub=0.5' set 'Osc 2 Sub=0.5' set 'Osc 2 Level=0.8' set 'Ring Mod Level=0.5' set 'Noise Level=0.3' set 'High-pass Part=3'
  set 'Filter Part=3' set 'Amp Part=1' set 'Chorus Part=2' set 'Matrix 2 Source=9' set 'Matrix 2 Destination=5' set 'Matrix 2 Amount=0.3')
host $heavy $all8 run 1 state
# the same with Digi-Y83's operators, the heaviest oscillator, one moving the other's index, and Twin-Y77's ring modulator
host $heavy set 'Ring Modulator Part=1' set 'Osc 1 Part=6' set 'Osc 2 Part=6' set 'Osc 1 Feedback=1' set 'Osc 2 Feedback=1' set 'Matrix 3 Source=10' set 'Matrix 3 Destination=14' set 'Matrix 3 Amount=0.3' $all8 run 1 state
# and with two wavetables, which run at a clock of their own
host $heavy set 'Osc 1 Part=8' set 'Osc 2 Part=8' set 'Osc 1 Wave=15' set 'Osc 2 Wave=12' $all8 run 1 state
# a part's plate steps to the next one; its module changes with it, and so do the controls that are there to move
expect 'Filter Part = 1.0000' open click 315 287 get 'Filter Part'
expect 'Cutoff = 0.9*' open click 315 287 run .1 drag 178 344 -20 get Cutoff
expect 'High-pass Position = 1.0000' open click 90 287 run .1 drag 76 344 -20 get 'High-pass Position'
expect 'High-pass Position = 0.0000' open drag 76 344 -20 get 'High-pass Position'
expect 'Env 1 Part = 2.0000' open click 592 287 click 592 287 get 'Env 1 Part'
expect 'Mode = 2.0000' open click 1098 557 get Mode
expect 'Matrix 2 Source = 2.0000' open drag 511 548 -30 get 'Matrix 2 Source'
expect 'Matrix 1 Amount = 0.7*' open drag 667 510 -40 get 'Matrix 1 Amount'
# the operators have controls of their own
expect 'Osc 1 Ratio = 2.0000' open set 'Osc 1 Part=6' run .1 click 196 123 get 'Osc 1 Ratio'
expect 'Osc 1 Index = 0.8*' open set 'Osc 1 Part=6' run .1 drag 291 144 -10 get 'Osc 1 Index'
# String-A74's oscillator, eight voices on one clock, and its own waves
host set 'Osc 1 Part=7' set 'Osc 2 Part=7' set 'Osc 2 Level=0.8' set 'Osc 1 Sub=0.5' $all8 run 1 state
expect 'Osc 1 Wave = 11.0000' open set 'Osc 1 Part=7' run .1 click 52 156 get 'Osc 1 Wave'
# Twin-Y77's filter has a second cutoff, and which the others don't show
expect 'Filter HP Cutoff = 0.6*' open set 'Filter Part=8' run .1 drag 169 344 -20 get 'Filter HP Cutoff'
expect 'Filter HP Cutoff = 0.3071' open drag 169 344 -20 get 'Filter HP Cutoff'
# Twin-Y77's ring modulator in its slot; a drag in the empty one does nothing
expect 'Ring Modulator Part = 1.0000' open click 1055 287 get 'Ring Modulator Part'
expect 'Ring Modulator Mix = 0.8*' open set 'Ring Modulator Part=1' run .1 drag 959 344 -20 get 'Ring Modulator Mix'
expect 'Ring Modulator Mix = 0.5000' open drag 959 344 -20 get 'Ring Modulator Mix'
# every part of the filter slot is chosen while a chord sounds, and it goes on sounding
host open midi 90 30 64 midi 90 37 64 run .3 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 click 315 287 run .1 > target/check/frankensynth26_swap.txt
[[ $(grep -c 'peak 0.[0-9]*[1-9]' target/check/frankensynth26_swap.txt) == 10 ]] && echo "ok   parts change under a chord" || { echo "FAIL a part is silent"; exit 1; }
bent '220-220 24[67]-24[67] 220-220 ' set Drift=0 run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
host open hold 300 736 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey knob waits until it reaches the cutoff
expect 'Cutoff = 0.7*' open midi BF 15 10 run .1 midi BF 15 60 run .1 click 700 20 click 700 20 get Cutoff
# a patch, as in the manual's picture
host open ctl '{"cmd":"patch","name":"cheap clock"}' midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1 shot target/check/frankensynth26.png
# a cable from jack to jack, moved to another input, and pulled out again; its plug, and not a control under the cable, is what the mouse gets
wired() { local want="$1"; shift; local got=$(host open "$@" ctl '{"cmd":"cables"}' | sed -n 's/^ctl {"cables":\(\[[^]]*\]\).*/\1/p' | tail -1)
  [[ $got == $want ]] && echo "ok   cables: $got" || { echo "FAIL cables: wanted $want, got $got"; exit 1; }; }
wired '["osc1 > fm2"]' pull 343 237 333 0
wired '["osc1 > pw2"]' pull 343 237 333 0 pull 676 237 76 0
wired '[]' pull 343 237 333 0 pull 676 237 0 60
wired '["lfo > cut_env"]' ctl '{"cmd":"cables","plug":["lfo > cut_env"]}' click 700 25 click 700 25
# cables from every part to every other, eight voices with both heaviest oscillators; then the same patch without them
dense='["osc2 > key1","noise > fm1","env1 > pw1","lfo > key2","osc1 > fm2","held > pw2","sub1 > sync2","filter > ring_a","osc2 > ring_b","osc1 > in1","osc2 > in2","ring > in_ring","noise > in_noise","mix > hpf_in","hpf > filter_in","env2 > cut_env","osc2 > cut_lfo","key > cut_key","lfo > gate1","filter > vca_in","chorus > vca_add","env1 > vca_cv","osc2 > sh_in","sub2 > sh_trig","ring > row1","osc1 > row2","held > row3","pressure > row4","velocity > row5","wheel > row6","chorus > rm_in","rm > amp_in","amp > chorus_in","voices > out_in"]'
[[ $(host open $heavy ctl "{\"cmd\":\"cables\",\"plug\":$dense}" $all8 run 1 | tee target/check/frankensynth26_dense.txt | grep -c 'peak 0.[0-9]*[1-9]') -ge 1 ]] && grep '^run' target/check/frankensynth26_dense.txt || { echo "FAIL a dense patch is silent"; exit 1; }
host open $heavy $all8 run 1
# plugged and unplugged under a chord
host open midi 90 30 64 midi 90 37 64 run .2 ctl '{"cmd":"cables","plug":["osc1 > cut_lfo"]}' run .2 ctl '{"cmd":"cables","unplug":["cut_lfo"]}' run .2 > target/check/frankensynth26_plug.txt
[[ $(grep -c 'peak 0.[0-9]*[1-9]' target/check/frankensynth26_plug.txt) == 3 ]] && echo "ok   cables under a chord" || { echo "FAIL a cable silences the chord"; exit 1; }
use Frankensynth-26 Fr26; has_effects 962 26 1316 200
