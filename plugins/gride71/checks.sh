# What scripts/check.sh tries with this plug-in, with its functions
use Grid-E71 Gd71
host midi 90 3c 64 run 1 state
holes=(); for r in out1 out2 osc1 osc2 osc3_sq osc3_ramp noise key_pitch key_touch filter trapezoid envelope ring reverb stick_x stick_y; do
  for c in ch1 meter ch2 env_in ring_a ring_b reverb_in filter_in osc1_freq osc2_freq osc3_freq decay_cv mix_cv filter_freq level1_cv level2_cv; do holes+="\"$r > $c\""; done; done
host ctl "{\"cmd\":\"cables\",\"plug\":[${(j:,:)holes}]}" midi 90 3c 64 run 1 run 2 | tail -1   # what all 256 pins cost
# pins: put in by a click, taken out by another, in the colour that was picked from the store
pins() { local want="$1"; shift; local got=$(host open ctl '{"cmd":"patch","name":"bare","values":{},"cables":[]}' "$@" ctl '{"cmd":"cables"}' | grep -o '"cables":\[[^]]*\]' | tail -1)
  [[ $got == "\"cables\":[$want]" ]] && echo "ok   pins: $got" || { echo "FAIL pins: wanted $want, got $got"; exit 1; }; }
pins '"osc2 > ch1"' click 657 328
pins '' click 657 328 click 657 328
pins '"osc2 > ch1 red"' click 774 541 click 657 328
pins '"noise > filter_in green"' click 848 541 click 762 373
# the pins are saved with the project
host ctl '{"cmd":"cables","plug":["noise > ch1 green","osc3_sq > osc1_freq red"]}' midi 90 3c 64 run .5 state
# a new one makes a sound at once; a drone is silent until a key, goes on after it, and loading another patch stops it
drone=(open ctl '{"cmd":"patch","name":"north pier"}')
quiet() { local what="$1"; shift; [[ $(host "$@" | tail -1) == *'peak 0.0000'* ]] && echo "ok   $what" || { echo "FAIL $what"; exit 1; }; }
loud() { local what="$1"; shift; host "$@" | tail -1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   $what" || { echo "FAIL $what"; exit 1; }; }
quiet "a drone is silent until a key" $drone run 2
loud "it goes on after the key" $drone midi 90 3c 64 run .5 midi 80 3c 0 run 3 run .5
quiet "another patch stops it" $drone midi 90 3c 64 run 1 midi 80 3c 0 run .1 ctl '{"cmd":"patch","name":"engine room"}' run 1 run 1
loud "ATTACK starts it" $drone run 1 click 1196 527 run 1
loud "PLAY starts it" $drone run 1 click 350 616 run 1
expect 'Joystick Up = 0.8*' open drag 1083 531 -20 get 'Joystick Up'
expect 'Meter = 1.0000' open click 294 78 get Meter
expect 'Sequencer = 1.0000' open click 294 616 get Sequencer
expect 'Sequencer = 0.0000' open click 350 616 click 350 616 get Sequencer
loud "panel key" open hold 595 728 0 0 run .3
# a Launchkey knob waits until it reaches the filter's frequency
expect 'Filter Frequency = 0.75*' open midi BF 18 10 run .1 midi BF 18 60 run .1 click 700 20 click 700 20 get 'Filter Frequency'
host open ctl '{"cmd":"patch","name":"vortex swirl"}' midi 90 3c 64 run 1.2 shot target/check/gride71.png
