# What scripts/check.sh tries with this plug-in, with its functions
use Poly-S78 Po78
host midi 90 30 64 midi 90 34 64 midi 90 37 64 midi 90 3B 64 midi 90 3E 64 run 1 state
host open midi 90 30 64 midi 90 34 64 midi 90 37 64 shot target/check/polys78.png
# the control socket: a patch from the library, a set by text, a mistake that must change nothing, notes, and the list
said() { local want="$1"; shift; host "$@" | grep '^ctl' | tail -1 | grep -qF "$want" && echo "ok   $want" || { echo "FAIL wanted $want"; exit 1; }; }
said '"id":"cutoff","max":1.0,"min":0.0,"name":"Cutoff","text":"5.9","value":0.588' ctl '{"cmd":"patch","name":"rule the world chords"}' ctl '{"cmd":"get"}'
said '"text":"Full"' ctl '{"cmd":"set","values":{"track":"Full"}}' ctl '{"cmd":"get"}'
expect 'Cutoff = 0.2500' open ctl '{"cmd":"set","values":{"cutoff":0.25}}' click 480 60 get Cutoff
said '"text":"5.0","value":0.5' ctlbad '{"cmd":"set","values":{"cutoff":0.25,"nonsense":1}}' ctl '{"cmd":"get"}'
said '"name":"Voices","text":"10"' ctl '{"cmd":"set","values":{"voices":10}}' ctl '{"cmd":"get"}'
said '"preset":"Warm Pad"' ctl '{"cmd":"patch","name":"warm pad"}' ctl '{"cmd":"info"}'
levels() { host "$@" | sed -n 's/^run.*peak \([^ ]*\).*/\1/p' | tr '\n' ' '; }
# notes; then a held pedal, which only panic ends
got=$(levels ctlbad '{"cmd":"notes","on":[60]}' run .1 ctl '{"cmd":"notes","on":[60]}' run .2 midi B0 40 7F run .05 ctl '{"cmd":"notes","off":[60]}' run 3 run .1 ctl '{"cmd":"panic"}' run 6 run .1)
[[ $got == '0.0000 0.'*[1-9]*' 0.'*' 0.'*' 0.'*' 0.0000 ' && ${${=got}[4]} != 0.0000 ]] && echo "ok   notes and panic: $got" || { echo "FAIL notes and panic: $got"; exit 1; }
# the preset list: hover over one entry, click another
host open click 1079 27 rclick 390 162 shot target/check/list.png
expect 'Cutoff = 0.3300' open click 1079 27 click 390 243 click 480 60 get Cutoff
# the command-line tool against a synth running in real time, for as long as the tool needs
target/auhost $DYLIB $SUB live 900 > target/check/live.txt 2>&1 & local pid=$!
answers
$s patch "warm pad"; $s set cutoff=0.7 track=Full fx_chorus=On fx_chorus_mix=0.3 fx_echo_time='250 ms'; $s play "60+64:.3:.1 67:.2:~ 72:.2"
rm -f target/check/saved.json; $s save target/check/saved.json; for x in '"cutoff": 0.7' '"fx_chorus": 1.0' '"fx_chorus_mix": 0.3' '"fx_echo_time": 0.25'; do grep -q "$x" target/check/saved.json; done
[[ $($s get track) == *Full* && $(scripts/synth list) == *"process $pid, preset Warm Pad"* ]] || { echo "FAIL scripts/synth"; kill $pid; exit 1; }
kill $pid; ended $pid; [[ $(<target/check/live.txt) != *'peak 0.0000'* ]] && echo "ok   scripts/synth" || { echo "FAIL scripts/synth played nothing"; exit 1; }
use Poly-S78 Po78; has_effects
