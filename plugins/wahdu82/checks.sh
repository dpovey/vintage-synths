# What scripts/check.sh tries with this plug-in, with its functions
use Wah-Du82 aufx:Wd82
# the pedal decides how loud a tone is; off, it goes through unchanged; and it ends after its input
for SUB in aufx:Wd82 aufx1:Wd82 aufx11:Wd82; do
  through '*peak 0.4[67]* *' tone 440 .1 set Pedal=0 run .5 run .5
  through '*peak 0.08* *' tone 440 .1 set Pedal=1 run .5 run .5
  through '*changed 0.0000000' tone 440 .3 run .5 set On=0 run .5 run .5
  through '*peak 0.0000 *' tone 440 .3 run .5 tone 0 0 run .5 run .5
done
# a foot pedal over MIDI, as controller 11 or 4, on any channel; heard with the window closed too, and kept by a project; the host's own moves win if they come later
through '*peak 0.4[67]* *' tone 440 .1 run .5 midi B0 0B 00 run .5 run .5
through '*peak 0.08* *' tone 440 .1 run .5 midi B3 04 7F run .5 run .5
through '*peak 0.11* *' tone 440 .1 run .5 midi B0 01 7F run .5 run .5   # the modulation wheel is a synth's
SUB=aufx:Wd82
host tone 440 .3 run .1 info | grep -qx 'tail 2.000 s' && echo "ok   tail" || { echo "FAIL tail"; exit 1; }
host set Pedal=.7 set Level=.3 set On=0 tone 440 .3 run .1 state
expect 'Pedal = 0.5039' open midi B0 0B 40 run .1 click 30 450 click 30 450 get Pedal
expect 'Pedal = 0.3000' open midi B0 0B 40 run .1 click 30 450 click 30 450 set Pedal=.3 run .1 click 30 450 get Pedal
host run .1 midi B0 0B 60 run .1 save target/check/wahdu82.aupreset > /dev/null
expect 'Pedal = 0.7559' load target/check/wahdu82.aupreset get Pedal
expect 'Pedal = 0.[78]*' open drag 290 235 -80 get Pedal
expect 'Pedal = 0.5000' open drag 290 235 -80 twice 290 235 get Pedal
expect 'On = 0.0000' open click 490 100 get On
expect 'Level = 0.[6-7]*' open drag 90 364 30 get Level
host open tone 440 .3 shot target/check/wahdu82.png
