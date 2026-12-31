# What scripts/check.sh tries with this plug-in, with its functions
use Mono-K78 Mo78
hot=(set 'VCO 2 Level=1' set 'High-Pass Peak=1' set 'Low-Pass Peak=1')
host $hot midi 90 30 64 run 1 state
host $hot ctl '{"cmd":"cables","plug":["mg_tri > vca_in","vca > total","signal > ext","white > hp_freq"]}' midi 90 30 64 run 1 run 4 | tail -1   # what it costs
expect 'Low-Pass Cutoff = 0.8[0-4]*' open drag 510 112 -30 get 'Low-Pass Cutoff'
expect 'VCO 2 Wave Form = 3.0000' open click 230 88 get 'VCO 2 Wave Form'
expect 'VCO 1 Scale = 0.0000' open click 51 280 get 'VCO 1 Scale'
expect 'Filter Type = 1.0000' open click 160 543 get 'Filter Type'
# the switch by the keys grounds its jack while it is down
pushed=(open ctl '{"cmd":"cables","plug":["button > trig"]}' midi 90 30 64 midi 80 30 0 run 1)
[[ $(host $pushed run .3 | tail -1) == *'peak 0.0000'* ]] && host $pushed hold 150 694 0 0 run .3 | tail -1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   momentary switch" || { echo "FAIL momentary switch"; exit 1; }
# cables, dragged from jack to jack: from either end; a second plug takes the place of the first; an input's plug is moved or taken out; and
# two outputs, or a jack and nothing, are not joined
cables() { local want="$1"; shift; local got=$(host open "$@" ctl '{"cmd":"cables"}' | grep -o '"cables":\[[^]]*\]' | tail -1)
  [[ $got == "\"cables\":[$want]" ]] && echo "ok   cables: $got" || { echo "FAIL cables: wanted $want, got $got"; exit 1; }; }
plug=(pull 881 216 61 -81)
cables '"mg_tri > freq"' $plug
cables '"mg_tri > freq"' pull 942 135 -61 81
cables '"sh > freq"' $plug pull 967 340 -25 -205
cables '"mg_tri > lp_freq"' $plug pull 942 135 152 0
cables '' $plug pull 942 135 0 100
cables '' pull 881 216 86 124 pull 881 216 0 60
# they are saved with the project, and a damaged one leaves them alone
wired=(ctl '{"cmd":"cables","plug":["mg_tri > vca_in","vca > total","signal > ext"]}')
host $wired midi 90 30 64 run .5 state
cables '"vca > total","signal > ext","mg_tri > vca_in"' $wired ctl '{"cmd":"cables","plug":["mg_tri > nowhere"]}'
# nothing sounds before the first key, though the amplifier is held open; then it goes on without one
drone=(ctl '{"cmd":"cables","plug":["button > gain"]}')
[[ $(host $drone run 1) == *'peak 0.0000'* ]] && echo "ok   silent until a key" || { echo "FAIL it drones by itself"; exit 1; }
host $drone midi 90 30 64 run .5 midi 80 30 0 run 1 run .5 | tail -1 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   a cable holds it open" || { echo "FAIL the drone stops"; exit 1; }
# the wheel bends until its jack is in use
bent '2[12]?-2[12]? 24[67]-24[67] 2[12]?-2[12]? ' run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
bent '2[12]?-2[12]? 2[12]?-2[12]? ' ctl '{"cmd":"cables","plug":["wheel > lp_freq"]}' run .3 run .5 midi E0 7F 7F run .3 run .5
host open hold 300 680 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey knob waits until it reaches the cutoff
expect 'Low-Pass Cutoff = 0.7*' open midi BF 17 10 run .1 midi BF 17 60 run .1 click 700 20 click 700 20 get 'Low-Pass Cutoff'
# a project from before the external signal processor sounds as the same settings do now, and has its cables
old=(load plugins/monok78/before-external.aupreset); play=(midi 90 30 64 run 1 midi 80 30 0 midi 90 37 64 run 1)
cables '"vca > total","signal > ext","sh > hp_freq","mg_rect > clock","white > sh_in","mg_tri > vca_in"' $old
host $old run .1 $play raw target/check/monok78_old.raw > /dev/null
host set 'VCO 1 Wave Form=2' set 'VCO 2 Level=.7' set 'Low-Pass Peak=.8' set 'Low-Pass Cutoff=.45' set 'Filter Type=1' set 'FX Echo=1' set 'EG 1 Delay=.3' \
  ctl '{"cmd":"cables","plug":["mg_tri > vca_in","vca > total","signal > ext","white > sh_in","mg_rect > clock","sh > hp_freq"]}' save target/check/monok78.aupreset > /dev/null
host load target/check/monok78.aupreset run .1 $play raw target/check/monok78_new.raw > /dev/null
cmp target/check/monok78_old.raw target/check/monok78_new.raw && echo "ok   an old project" || { echo "FAIL an old project sounds different"; exit 1; }
# the external signal processor: its knobs, its switch, and its jacks
expect 'Signal Level = 0.8*' open drag 891 475 -20 get 'Signal Level'
expect 'Threshold Level = 0.[67]*' open drag 1155 475 20 get 'Threshold Level'
expect 'Pitch Follow = 1.0000' open click 392 543 get 'Pitch Follow'
cables '"signal > esp_in"' pull 1288 62 -408 357
cables '"esp_trig > trig"' pull 1292 419 -43 -141
cables '"esp_env > gain"' pull 1251 419 -103 -284
host ctl '{"cmd":"cables","plug":["signal > esp_in","esp_cv > vco2_cv","esp_amp > ext","esp_env > hp_freq","esp_filter > total"]}' set 'VCO 2 Level=1' midi 90 30 64 run 1 state
# the second Audio Unit goes on a track, whose sound plays it at its own pitch, and goes through its filters; it is silent when the track is
for SUB in aufx:Mi78@1 aufx1:Mi78@1 aufx11:Mi78@1; do
  through '*peak 0.[0-9]*[1-9] * pitch 2[12]?.? to 2[12]?.? Hz*' tone 220 .2 set 'Low-Pass Cutoff=.4' run 1 run .5
  through '*peak 0.0000 *' run 1
  through '*peak 0.0000 *' ctl '{"cmd":"cables","plug":["button > gain"]}' run 1
  through '*peak 0.0000 *' tone 220 .2 ctl '{"cmd":"cables","plug":["button > gain"]}' run 1 tone 220 0 run 1 run 1
  through '*peak 0.[0-9]*[1-9] * pitch 2[12]?.? to 2[12]?.? Hz*' tone 220 .2 set 'VCO 1 Level=0' ctl '{"cmd":"cables","plug":["button > gain","esp_amp > ext"]}' run 1 run .5
done
SUB=aufx:Mi78@1
host tone 220 .2 set 'Pitch Follow=1' set 'Low Cut Freq=.2' ctl '{"cmd":"cables","plug":["esp_env > lp_freq"]}' run 1 state
host open hold 300 680 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL the panel key of the Insert is silent"; exit 1; }
host open ctl '{"cmd":"patch","name":"second player"}' tone 220 .3 run 1 shot target/check/monok78_insert.png
SUB=Mo78
# a patch, as in the manual's picture
host open ctl '{"cmd":"patch","name":"late arrival"}' $wired midi 90 40 64 run 1 shot target/check/monok78.png
use Mono-K78 Mo78; has_effects 1262 543 1232 187
use Mono-K78 aufx:Mi78@1; has_effects
