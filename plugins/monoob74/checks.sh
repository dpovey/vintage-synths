# What scripts/check.sh tries with this plug-in, with its functions
use Mono-Ob74 Mo74
host midi 90 24 64 midi 90 30 64 run 1 midi 80 24 0 run 1 midi 80 30 0 run 3 state
# a knob drag, a switch's printed position, two rockers, a preset
expect 'VCF Resonance = 0.3*'     open drag 627 132 -24 get "VCF Resonance"
expect 'VCO 1 Mod Source = 1.0000' open click 275 295 get "VCO 1 Mod Source"
expect 'Sync = 1.0000'            open click 350 322 get "Sync"
expect 'Voices = 1.0000'          open click 143 462 get "Voices"
expect 'VCF Resonance = 0.1000'   open click 1194 20 click 1194 20 get "VCF Resonance"
# a Launchkey MK4 encoder far from the filter's frequency waits, then crosses it
expect 'VCF Frequency = 0.6000' open midi BF 15 10 run .1 click 440 20 get "VCF Frequency"
expect 'VCF Frequency = 0.7*'   open midi BF 15 10 run .1 midi BF 15 60 run .1 click 440 20 click 440 20 get "VCF Frequency"
host open midi 90 30 64 shot target/check/monoob74.png
use Mono-Ob74 Mo74; has_effects 876 20 1180 207
