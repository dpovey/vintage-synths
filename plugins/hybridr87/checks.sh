# What scripts/check.sh tries with this plug-in, with its functions
use Hybrid-R87 Hy87
# all 32 partials, sixteen voices of one tone and eight of both, as the original computes them and clean
all16=(); for n in 24 28 2b 30 34 37 3c 40 43 48 4c 4f 54 58 5b 60; do all16+=(midi 90 $n 64); done
for sound in 0 1; do for mode in 0 1; do for s in 1 6; do
  host set Sound=$sound set "Key Mode=$mode" set "Upper Structure=$s" set "Lower Structure=$s" set 'U2 On=1' set 'L2 On=1' $all16 run 1 state
done; done; done
# a patch by its bank and number (values are counted from 0 here); the edit buttons, a group, a page, and a value by the ten keys, by INCREMENT and by a drag on the display
expect 'Upper Structure = 1.0000' open click 476 194 click 876 194 get 'Upper Structure'
expect 'Upper Structure = 5.0000' open click 994 137 click 994 87 get 'Upper Structure'
edit=(open click 734 155 click 520 194)
expect 'U1 TVF Env T2 = 42.0000' $edit click 947 194 click 675 102 click 994 112 click 1036 137 click 1078 162 get 'U1 TVF Env T2'
expect 'U1 TVF Cutoff = 81.0000' $edit click 924 137 get 'U1 TVF Cutoff'
expect 'U1 TVF Cutoff = [89]?.0000' $edit drag 590 102 -30 get 'U1 TVF Cutoff'
expect 'Upper Fine Tune = 43.0000' open click 479 155 click 994 162 click 994 87 click 1078 162 get 'Upper Fine Tune'
# COPY, and UNDO
expect 'L1 TVF Cutoff = 81.0000' $edit click 924 137 click 856 112 run .1 get 'L1 TVF Cutoff'
expect 'L1 TVF Cutoff = 80.0000' $edit click 924 137 click 856 112 run .1 click 856 137 run .1 get 'L1 TVF Cutoff'
# COMPARE brings the patch back as it was, and then the edited one
edited=(open click 476 194 click 876 194 run .1 click 734 155 click 698 194 click 924 162 run .1 click 856 87 run .1)
expect 'Upper Structure = 1.0000' $edited get 'Upper Structure'
# UNDO brings back the patch before, and its name for COMPARE
expect 'Upper Structure = 1.0000' open click 476 194 click 876 194 run .1 click 406 162 run .1 click 856 137 run .1 get 'Upper Structure'
# a click on an empty place of the display, or on it while comparing, changes nothing
expect 'Lower Fine Tune = 50.0000' open click 784 155 click 924 194 drag 756 102 -30 get 'Lower Fine Tune'
expect 'U1 TVF Cutoff = 81.0000' $edit click 924 137 run .1 click 856 87 run .1 click 590 102 run .1 get 'U1 TVF Cutoff'
# WRITE needs a bank as well as a number
expect 'Upper Structure = 2.0000' open click 476 194 click 876 194 run .1 click 924 112 click 876 194 click 384 194 click 476 194 click 842 194 run .1 click 424 194 click 476 194 click 876 194 run .1 get 'Upper Structure'
# a patch written to the card's second place is still there after another; without a card there is nothing
expect 'Upper Structure = 1.0000' open click 476 194 click 876 194 run .1 click 924 112 click 476 194 click 876 194 click 384 194 click 476 194 click 842 194 run .1 click 424 194 click 476 194 click 876 194 run .1 get 'Upper Structure'
expect 'Upper Structure = 0.0000' open click 424 194 click 476 194 click 876 194 run .1 get 'Upper Structure'
host ctlbad '{"cmd":"load","file":"f0410014120000002400f7"}' | grep -q '"ok":false' && echo "ok   a broken file is refused" || { echo "FAIL a broken file was taken"; exit 1; }
# the stick moves both balances, the buttons and the volume by the keys, the lever
expect 'Upper Partial Balance = 7?.0000' open pull 326 124 12 0 get 'Upper Partial Balance'
expect 'Tone Balance = 7?.0000' open pull 326 124 0 -12 get 'Tone Balance'
expect 'Chase = 1.0000' open click 118 312 get Chase
expect 'Sound = 1.0000' open click 118 284 get Sound
one=(set 'U1 WG Wave=0' set 'U1 WG Pulse Width=0' set 'U1 TVF Cutoff=50' set 'Reverb Balance=0')
bent '2(19|20)-220 24[67]-24[67] 2(19|20)-220 ' $one run .3 run .5 midi E0 7F 7F run .3 run .5 midi E0 00 40 run .3 run .5
bent '2(19|20)-220 24[67]-24[67] 2(19|20)-220 ' $one run .3 run .5 hold 86 428 60 0 run .3 run .5 drop run .3 run .5
host open hold 300 420 0 0 run .3 | grep -q 'peak 0.[0-9]*[1-9]' && echo "ok   panel key" || { echo "FAIL panel key is silent"; exit 1; }
# a Launchkey fader and a knob wait until they reach what they set
expect 'U1 TVA Level = 7[0-9].0000' open midi BF 05 10 run .1 midi BF 05 60 run .1 click 700 20 click 700 20 get 'U1 TVA Level'
expect 'Tone Balance = 50.0000' open midi BF 15 10 run .1 click 700 20 get 'Tone Balance'
# the drawer makes the window taller, its boxes work, and it shows the other tone
expect 'U1 TVF Cutoff = [89]?.0000' open click 406 137 run .1 drag 326 577 -8 get 'U1 TVF Cutoff'
expect 'L1 TVF Cutoff = [89]?.0000' open click 406 137 click 406 112 run .1 drag 326 577 -8 get 'L1 TVF Cutoff'
host open click 476 194 click 842 194 midi 90 30 64 midi 90 37 64 midi 90 40 64 run .1 shot target/check/hybridr87_folded.png click 406 137 run .1 shot target/check/hybridr87.png
use Hybrid-R87 Hy87; has_effects 1288 45 1239 206
