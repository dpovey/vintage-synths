# What scripts/check.sh tries with this plug-in, with its functions
use Mono-R82 Mo82
[[ $(host open onto docs/using.md | tail -1) == *refused* ]] && echo 'ok   a file that is dropped on it is refused' || { echo 'FAIL a synth without samples took a file'; exit 1; }
host midi 90 45 64 run 1 midi 80 45 0 run 1.5 run .5 state
# a slider dragged, a rotary switch by its label and by its knob, a slider switch by its label, the slide switch, presets
expect 'Cutoff = 0.85*'    open drag 701 142 -16 get Cutoff
expect 'Range = 3.0000'    open click 350 122 get Range
expect 'LFO Shape = 2.0000' open drag 196 144 -110 get 'LFO Shape'
expect 'Range = 1.0000'    open click 324 76 get Range   # its title is not a position
expect 'Sub Mode = 2.0000' open click 600 163 get 'Sub Mode'
expect 'VCA Mode = 1.0000' open click 892 154 get 'VCA Mode'
expect 'Trigger = 2.0000'  open drag 1026 122 40 get Trigger
expect 'Glide Mode = 1.0000' open click 125 426 get 'Glide Mode'
expect 'Bend Range = 12.0000' open drag 28 460 -30 get 'Bend Range'
expect 'Resonance = 0.8200' open click 731 255 click 731 255 get Resonance
# the arpeggio buttons: one at a time, and pushing the lit one turns it off; hold; the clock by its label and its knob
expect 'Arpeggio = 2.0000' open click 190 247 click 223 247 get Arpeggio
expect 'Arpeggio = 0.0000' open click 190 247 click 190 247 get Arpeggio
expect 'Hold = 1.0000'     open click 302 247 get Hold
expect 'Arpeggio Clock = 4.0000' open click 397 236 get 'Arpeggio Clock'
expect 'Arpeggio Clock = 6.0000' open drag 380 264 -180 get 'Arpeggio Clock'
expect 'Transpose = 2.0000' open click 163 474 get Transpose
expect 'Bend Filter = 1.0000' open drag 59 470 -30 get 'Bend Filter'
expect 'Bend Mod = 0.0000' open drag 92 455 30 get 'Bend Mod'
use Mono-R82 Mo82; has_effects 794 255 1092 180
