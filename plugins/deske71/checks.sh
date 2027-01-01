# What scripts/check.sh tries with this plug-in, with its functions
use Desk-E71 Dk71
host midi 90 3c 64 run 1 state
bare='{"cmd":"patch","name":"bare","values":{},"cables":[],"sequence":""}'
# what every pin there is costs
all=$(host ctl '{"cmd":"cables"}' | python3 -c '
import json, sys
jacks = json.loads(next(l for l in sys.stdin if l.startswith("ctl "))[4:])["jacks"]
print(json.dumps({"cmd": "cables", "plug": [o["id"] + " > " + i["id"] for o in jacks if o["out"] for i in jacks if not i["out"] and i["board"] == o["board"]]}))')
[[ $(grep -o '>' <<< $all | wc -l) -eq 5488 ]] && echo "ok   5488 holes" || { echo "FAIL the matrices have other holes"; exit 1; }
host ctl $all midi 90 3c 64 run 1 run 1 | tail -1
# 600 of them and a full sequencer are as they were in a new instance
big=$(python3 -c '
import json, sys
print(json.dumps({"cmd": "patch", "name": "big", "values": {}, "cables": json.loads(sys.argv[1])["plug"][::9][:600],
                  "sequence": ", ".join(f"{i % 3 + 1} {i * 31} {i * 31 + 20} {i % 64} {63 - i % 64}" for i in range(256))}))' $all)
what() { grep -o '"cables":\[[^]]*\]\|"notes":"[^"]*"' | sort | shasum; }
is=$(host ctl $big ctl '{"cmd":"cables"}' ctl '{"cmd":"sequence"}' save target/check/deske71.plist)
[[ $(grep -o ' > ' <<< $is | wc -l) -eq 600 && $(grep -o '"notes":.*' <<< $is | tr , '\n' | grep -c '[0-9] [0-9]') -eq 256 ]] || { echo "FAIL a large patch was not taken whole"; exit 1; }
was=$(what <<< $is)
now=$(host load target/check/deske71.plist run .1 ctl '{"cmd":"cables"}' ctl '{"cmd":"sequence"}' | what)
[[ $was == $now && $was != $(what < /dev/null) ]] && echo "ok   600 pins and 256 events are kept" || { echo "FAIL a large project changed"; exit 1; }
# pins: in by a click, out by another, in the colour that was picked
pins() { local want="$1"; shift; local got=$(host open ctl $bare "$@" ctl '{"cmd":"cables"}' | grep -o '"cables":\[[^]]*\]' | tail -1)
  [[ $got == "\"cables\":[$want]" ]] && echo "ok   pins: $got" || { echo "FAIL pins: wanted $want, got $got"; exit 1; }; }
pins '"osc1_ramp > filter1_in"' click 330 19 click 375 300
pins '' click 330 19 click 375 300 click 375 300
pins '"osc1_ramp > filter1_in green"' click 330 19 click 1117 80 click 375 300
# the search finds a row on the other page and turns to it
pins '"osc12_tri > filter1_freq"' click 330 19 click 1165 53 type 'osc 12 tri' click 1100 127 click 396 282
# an event drawn with the mouse
got=$(host open ctl $bare click 547 19 click 300 400 ctl '{"cmd":"sequence"}' | grep -o '"notes":"[^"]*"' | tail -1)
[[ $got == '"notes":"1 '* ]] && echo "ok   event: $got" || { echo "FAIL a click drew $got"; exit 1; }
# a new one makes a sound at once; a drone and a sequence are silent until a touch, go on after it, and loading another patch stops them
quiet() { local what="$1"; shift; [[ $(host "$@" | tail -1) == *'peak 0.0000'* ]] && echo "ok   $what" || { echo "FAIL $what"; exit 1; }; }
loud() { local what="$1"; shift; host "$@" | tail -1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   $what" || { echo "FAIL $what"; exit 1; }; }
for name in "time room" "long playing"; do
  own=(open ctl "{\"cmd\":\"patch\",\"name\":\"$name\"}")
  quiet "$name is silent until a key" $own run 2
  loud "$name goes on after it" $own midi 90 3c 64 run .5 midi 80 3c 0 run 3 run .5
  quiet "another patch stops $name" $own midi 90 3c 64 run 1 midi 80 3c 0 run .1 ctl '{"cmd":"patch","name":"slow lantern"}' run 1 run 1
done
loud "the song starts a sequence that goes by it" ctl '{"cmd":"patch","name":"long playing"}' run .6 play 0 run 1
# RECORD is off in a project that was saved with it on, and one press takes keys down
rec='{"cmd":"cables","plug":["upper_pitch > seq_ace_in","upper_gate > seq_key_in"]}'
host open ctl $bare ctl $rec run .6 shot target/check/deske71_rec.png click 917 463 get 'Sequencer Record' save target/check/deske71_rec.plist | grep -q 'Record = 1' || { echo "FAIL RECORD can't be pressed"; exit 1; }
got=$(host open load target/check/deske71_rec.plist run .6 get 'Sequencer Record' shot target/check/deske71_rec.png click 917 463 click 813 463 midi 90 3c 64 run .5 midi 80 3c 0 run .3 ctl '{"cmd":"sequence"}')
[[ $got == *'Record = 0.0000'*'"notes":"1 '* ]] && echo "ok   RECORD" || { echo "FAIL RECORD after a load: $got"; exit 1; }
loud "an envelope's START" open run .6 click 68 198 run .5
loud "REVERSE" open ctl '{"cmd":"patch","name":"long playing"}' run 1 click 760 463 run 1
loud "panel key" open hold 595 728 0 0 run .3
# a Launchkey MK2's PLAY and STOP
play=(midi B0 73 7F run .1 midi B0 73 00 run .1)
says seq_run=1 $play
says seq_run=0 $play midi B0 72 7F run .1 midi B0 72 00
expect 'Left Joystick Up = 0.*[1-9]*' open drag 616 494 -20 get 'Left Joystick Up'
for page in 330 440 547; do host open ctl '{"cmd":"patch","name":"long playing"}' click $page 19 midi 90 3c 64 run 2 shot target/check/deske71_$page.png; done
host open ctl '{"cmd":"patch","name":"long playing"}' midi 90 3c 64 run 2 shot target/check/deske71.png
