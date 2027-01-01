# What scripts/check.sh tries with this plug-in, with its functions
use Drum-K66 Dk66
host set 'Rhythm=1' set 'And Rhythm=4' set 'Row=1' set 'Guiro=1' set 'Cymbal 1 Level=1' set 'Preamp Gain=.6' midi 90 18 64 run 1 state
expect 'Volume = 0.[0-6]*' open drag 576 234 40 get Volume
expect 'Tempo = [0-9.]*' open drag 842 254 20 get Tempo
expect 'Run = 1.0000' open click 980 528 get Run
# a key's rhythm, and the switch for the row of names that counts
expect 'Rhythm = 3.0000' open click 356 530 get Rhythm
expect 'Row = 1.0000' open click 1080 280 get Row
expect 'Start By = 1.0000' open click 980 280 get 'Start By'
expect 'Quality = 1.0000' open click 622 28 run .1 get Quality
# a trimmer on the board
expect 'Preamp Gain = 0.[2-9]*' open drag 1081 110 -40 get 'Preamp Gain'
# a patch leaves START BY and QUALITY alone
says 'start=1 quality=1' set 'Start By=1' set Quality=1 run .1 ctl '{"cmd":"patch","name":"tea dance"}'
[[ $(loud midi 90 24 64 run .3) == 0.[0-9]*[1-9]* ]] && echo "ok   the run key" || { echo "FAIL the run key"; exit 1; }
finer midi 90 24 64
host open click 69 612 run .1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   a voice's name" || { echo "FAIL a voice's name is silent"; exit 1; }
# two rhythms, for the CPU
host set Run=1 set 'Tempo=0.8' set Rhythm=1 set 'And Rhythm=4' set Tambourine=1 set Guiro=1 set Quijada=1 run 1
host open ctl '{"cmd":"patch","name":"lid off"}' midi 90 18 64 run 1.05 shot target/check/drumk66.png
use Drum-K66 Dk66; has_effects 745 28 1110 205
