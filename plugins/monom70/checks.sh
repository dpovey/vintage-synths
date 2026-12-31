# What scripts/check.sh tries with this plug-in, with its functions
use Mono-M70 Mo70
host midi 90 24 64 midi 90 30 64 run 1 midi 80 24 0 run 1 midi 80 30 0 run 3 state
# a knob drag, a selector's printed position, a pointer knob drag, two rockers, a preset
expect 'Cutoff Frequency = 0.6*' open drag 893 130 -24 get "Cutoff Frequency"
expect 'Osc 1 Range = 1.0000'    open click 263 109 get "Osc 1 Range"
expect 'Osc 3 Waveform = 1.0000' open click 427 297 get "Osc 3 Waveform"
expect 'Osc 2 Range = 5.0000'    open drag 286 226 -90 get "Osc 2 Range"
expect 'Glide On = 1.0000'       open click 71 462 get "Glide On"
expect 'Osc 3 Control = 1.0000'  open click 224 320 get "Osc 3 Control"
expect 'Emphasis = 0.0800'       open click 1194 20 click 1194 20 get Emphasis
# a Launchkey MK4 encoder far from the cutoff waits, then crosses it
expect 'Cutoff Frequency = 0.5000' open midi BF 15 10 run .1 click 440 20 get "Cutoff Frequency"
expect 'Cutoff Frequency = 0.7*'   open midi BF 15 10 run .1 midi BF 15 60 run .1 click 440 20 click 440 20 get "Cutoff Frequency"
host open midi 90 30 64 shot target/check/monom70.png
use Mono-M70 Mo70; has_effects 876 20 1180 207
