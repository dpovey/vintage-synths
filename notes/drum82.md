# Drum-82: two sampled drum machines in one plug-in

Design and measurements, 29 December 2026, for whoever changes Drum-82 or the shared code it needs. Machine 1 is based on the Oberheim DMX (1980), machine 2 on the LinnDrum (1982). A switch on
the panel picks one, and with it the sounds, the controls and the whole look. The name follows the repo's rule, a kind and a year: 82 is the LinnDrum's, and 80 is taken by Drum-80.

[Interactive diagram](drum82-flow.html): what each original does at each point, and what Drum-82 does (download it and open it in a browser).

![Drawing of machine 1: dark panel with blue lines and wooden sides, ten faders over three rows of drum buttons, a red display, a keypad and a cream play button](drum82-machine-1.svg)

![Drawing of machine 2: near-black panel between light wooden ends, salmon outlines around pads, tuning knobs and a mixer of fifteen pan and volume sliders](drum82-machine-2.svg)

Both drawings are ours, at the plug-in's own size, 1240 × 690. The proportions come from the DMX manual's picture [1] and the CC0 panel layouts in MAME [5]. No maker's name, logo or model name is on either.

## What the originals are

| | DMX | LinnDrum |
|---|---|---|
| Sounds | 24 buttons on 8 voice cards, three to a card [1] | 23 buttons for 15 drums on 10 voice circuits [2, 3] |
| What cuts what off | Everything on one card: closed, accent and open hat; toms 1 to 3; toms 4 to 6; ride and crash; tambourine and rimshot; shaker and claps | Closed and open hat; snare and sidestick; all toms and congas. Bass, ride, crash, cabasa, tambourine, cowbell and claps each play on |
| Memory | 8 bits, companded; 4,096 values a card, 32,768 for the cymbals [4] | The same coding; 4,096 to 32,768 values [3] |
| Clock | One for each card. By its parts, with the trimmer in the middle: 41 kHz for the snare, 19 kHz for shaker and claps, 27 kHz for the rest. The captures we have run at 24 kHz | One shared by hats, cymbals, bass, claps, cabasa, tambourine and cowbell; one for snare and sidestick; one for toms and congas, set anew for each drum |
| Tuning | A trimmer on each card, under the lid: 6.4 semitones up, 4.7 down from the middle, by its parts; "half an octave" up or down in the manual | Knobs for snare, three toms and two congas, about an octave each. The shared clock has a trimmer inside |
| Filter after the converter | Six fixed poles on each card. Bass and toms: 9 dB down at 11 kHz. The others: 2 dB down at 8 kHz | Bass, toms and congas: four poles that open at the hit and close with a time constant of 0.1 s. Snare and sidestick: one pole at 23.7 kHz. The others: none. All pass a 15.9 kHz output stage, so mirror images above half the clock are heard |
| Fade | By its parts, bass and toms fade from 2 to 3 ms after the hit, with time constants of 27 and 56 ms | None but the filter's |
| Hi-hat | By its parts one recording, faded early for closed, later for accent and not at all for open. In the captures we have, the closed sound is a recording of its own | One recording, faded at two speeds; HIHAT DECAY sets the closed one |
| Loudness | Bass and snare have three buttons each, 8 dB apart from softest to loudest in the manual's specification, about 14 dB by the parts | Snare has three buttons; bass, hi-hat, cabasa, tambourine and ride have two, 12 dB apart by the parts; the rest one |
| Mixer | A fader for each card; pan fixed by resistors | Volume and pan for each of 15 drums and the click |
| Outputs | Stereo, mono and one for each card, before the faders | Stereo and one for each drum, which its faders don't affect |
| Swing | 50, 54, 58, 62, 66 or 71 %, on eighths or sixteenths | Six settings, A straight to F, with E an exact triplet; on eighths or sixteenths |
| Steps | Quantized to notes from 1/4 to 1/32, with triplets, or not at all | From 1/8 to 1/32, with triplets, or not at all |
| Patterns | 100 sequences of 1 to 99 bars, 50 songs | 49 patterns, 35 of them filled at the factory; songs of up to 99 patterns |

Both machines count 48 ticks to a beat, and the DMX's six percentages are 24, 26, 28, 30, 32 and 34 of them. The LinnDrum's manual gives no percentages. E as an exact triplet is 32 of 48, so we take its six to be the same.

## Decisions

| Question | Choice | Why |
|---|---|---|
| What is shared? | Pattern, tempo, swing, volume, outputs, start and stop | One beat can be heard on both machines. It is written once, by drum: the bass drum's row plays whichever bass drum is chosen |
| What does each machine keep? | Its own levels, pans and tunings, always saved | See [moving the switch](#moving-the-switch) |
| How is a drum tuned? | TUNE moves the clock. The memory's values are held as steps at that clock, then filtered | As in both originals: tuned down, a drum gets longer, darker and grainier. The filter stays where it is, so it isn't only a slower recording |
| How far? | 12 semitones either way, 0 in the middle, on both | Wider than either original; the manual says where theirs ended |
| What has a TUNE? | Machine 1: each card. Machine 2: the six drums that have a knob, and one trimmer for the shared clock | As in the originals. Shaker and claps can't be tuned apart, nor could they be |
| More drums than a DMX? | Two more cards, PERC 3 (cowbell, two claves) and PERC 4 (two congas, timbale) | We have those sounds. Changing cards in a slot, as owners did, would hide some of them. PERC 3 takes the metronome fader's place |
| What cuts what off? | A switch, SAME CARD on machine 1 and CUT OFF on machine 2: CUTS as in the table above, or RINGS, where only the hi-hats and the two snare chips do | Sharing a card is part of how these machines groove, but is a nuisance when a shaker stops the claps |
| Velocity? | 40 log (velocity / 127) dB, level only | 64 is 12 dB down, the LinnDrum's soft button; 100 is 4 dB down. In both originals loudness changes the level and not the tone |
| Which snare on machine 2? | SNARE CHIP, 1 or 2; 1 to start with. A ringing snare keeps its chip, and the next stroke has the new one | The recordings we have of LinnDrums hold two different snares, as owners could swap the chip. Taken at the stroke, an automated change can't click |
| Pattern loudness? | A plain step is velocity 100; a step on the accent row is 127, and on machine 1 the closed hat then plays its ACCENT sound | One accent row, as in Drum-80 |
| Hi-hat keys? | 42 closed, 44 accent (closed on machine 2), 46 open | General MIDI's pedal hat has no other use here |
| Separate outputs? | 16 more stereo outputs, by drum and not by card, when OUTPUTS is on APART; after the level, before the pan. [The table below](#the-drums) says which drums share one | A host's bass drum channel stays the bass drum when the switch moves. As in Drum-80, not as in the originals, whose outputs come before the faders. The plug-in format we use allows 16 |
| Pan on machine 1? | Trimmers, which start where the DMX's resistors put each card | The original's stereo picture, but movable |
| Swing? | The six settings above, for steps of 1/16 and 1/32; triplets stay even. Machine 1 prints them as percentages, machine 2 as A to F | One parameter. It is the shared step clock's swing, which Drum-79 uses too |
| Pattern? | A, B and fill, 16 steps; a row of accents and 18 drums | Drum-80's grid, so one grid to learn. A 2-bar pattern is A and B in turn |
| The keypad of machine 1? | Types a patch's number; `<` and `>` step through the patches | It chose sequences on the original |
| PERC on machine 2? | The upper row of buttons plays the percussion printed above it, until PERC is pressed again | As on the original. It changes the buttons only, no sound or setting |

**Left out:** recording a pattern by playing it, songs, tape, the metronome, and swing for some drums only; a host does these better. Also sounds loaded by the user, and:

- **Loudness for each drum's own step.** Both originals have it. Here an accented step raises every drum on it, so a loud and soft hi-hat under a steady bass drum can't be written in the pattern; a host's notes can. Three states a step would add 54 parameters. They can come later without changing a saved project.
- **The DMX's fade of bass and toms.** The sounds were shaped to captures of the bare chips and passed by ear without it. With it they would be 31 dB (bass) and 15 dB (toms) lower after 0.1 s.

**Not from either maker:** the originals' factory patterns. All rhythms are ours.

## The drums

One table decides what a key, a row and an output play. Rows are in the drawer's order, after the accents.

| Row | Key | Machine 1 (card) | Machine 2 (channel) | Output |
|---|---|---|---|---|
| Bass | 36 | Bass (BASS) | Bass | Bass |
| Snare | 38 | Snare (SNARE) | Snare, chip 1 or 2 | Snare |
| Rim shot | 37 | Rim shot (PERC 1) | Sidestick | Rim Shot |
| Claps | 39 | Claps (PERC 2) | Claps | Claps |
| Closed hat | 42 | Closed; accent on an accented step (HI-HAT) | Closed | Hi-Hat |
| Open hat | 46 | Open (HI-HAT) | Open | Hi-Hat |
| Low tom | 43 | Tom 5 (TOMS) | Low tom | Lo Tom |
| Mid tom | 47 | Tom 3 (TOMS) | Mid tom | Mid Tom |
| High tom | 50 | Tom 1 (TOMS) | High tom | Hi Tom |
| Ride | 51 | Ride (CYMBAL) | Ride | Ride |
| Crash | 49 | Crash (CYMBAL) | Crash | Crash |
| Cowbell | 56 | Cowbell (PERC 3) | Cowbell | Cowbell |
| Shaker | 70 | Shaker (PERC 2) | Cabasa | Shaker |
| Tambourine | 54 | Tambourine (PERC 1) | Tambourine | Tambourine |
| Low conga | 64 | Low conga (PERC 4) | Low conga | Congas |
| High conga | 62 | High conga (PERC 4) | High conga | Congas |
| Clave | 75 | High clave (PERC 3) | nothing | Claves |
| Timbale | 65 | Timbale (PERC 4) | nothing | Timbale |
| keys only | 44, 48, 45, 41, 77 | Accent hat, toms 2, 4 and 6, low clave | 44 closed hat, 48 high, 45 mid and 41 low tom, 77 nothing | their drum's |

The DMX makes its six toms from three recordings, two buttons sharing one at another clock. So do we: toms 2 and 3 are tom 1 at a clock 2.8 and 5.3 semitones lower, and tom 5 is tom 4 at 2.8 lower.

## Moving the switch

`machine` is an ordinary parameter, so a host can automate it. When it moves:

1. Voices of the old machine fade to nothing in 10 ms. New strokes play on the new machine at once.
2. The pattern keeps its place, and a key that holds the pattern running goes on doing so.
3. The new machine's levels, pans and tunings are taken as they stand, without a glide from old values.
4. Effects, volume and latency stay the same; both machines have the same delay through the plug-in.

| What | Rule |
|---|---|
| Parameters | About 140: 15 shared, 57 pattern rows, 30 for machine 1 (`m1_`) and 39 for machine 2 (`m2_`). All exist at all times; the panel shows those of the chosen machine |
| Automation | Moves the hidden machine too, silently. An automated switch moves at the start of the host's buffer, as every parameter of these plug-ins does, so a stroke in the last few milliseconds before a bar line may already be the new machine's |
| Saved projects | Hold both machines |
| Patches | Each names its machine, and sets that machine and everything shared except START BY and OUTPUTS, which belong to the project, as in Drum-80. The other machine's settings stay as they are. A patch that names no machine is one of machine 1; saving always writes the machine |
| Init | Resets the machine that is showing and what is shared, and leaves the switch where it is |
| Undo | Moving the switch is one step in the host's undo, and changes nothing else |
| Control surfaces | The default faders and knobs follow the switch. One the user assigns to a machine's own control works while that machine is showing, and the same fader can have another job on the other. After a switch every fader lets go, and does nothing until it passes the new value |
| Window | Both panels have one size and one drawer, so nothing jumps. The switch and EFFECTS are at the same place on both |

On a Launchkey 61, machine 1 has the first eight cards and volume on the faders and their TUNE on the knobs. Machine 2 has bass, snare, hi-hat, claps, three toms, crash and volume on the faders, and the seven knobs of its
TUNING box and the shared trimmer on the knobs. The 16 pads send notes 36 to 51, a full kit on either machine.

## Shared code it brought

| Change | Where | Who else it touches |
|---|---|---|
| Two sides: which parameter is the switch, and which belong to each side. Patches, remote control, Init and saving go by it | `Sides` in `synth-surface`, which `synth-plugin` passes on | None: an instrument without sides behaves as before |
| Faders and knobs for each side | `synth-plugin` and `synth-surface`: a second table of bindings, picked by the switch, which also makes every fader let go | None, as above |
| How hard a button on the panel strikes | `panel_hard` in `synth-surface`: 0.8 unless a look says otherwise | None: 0.8 is what it was |
| A look for two machines in one case, with a drawer for 19 rows | `machines.rs` and `draw/machines/` in `synth-panel`, a drawing for each machine | None |
| `Drummer::swing` | `rhythm` in `synth-dsp`, passed on to its clock | None: without a call it is straight |
| Steps held at a movable clock, and 8-bit companded values | `stairs` and `companded` in `synth-dsp` | None |

## The sounds

They come from our own project of free drum sounds: our MIT synthesis and edited CC0 recordings, with source and licence listed for each in `plugins/drum82/SOURCES.md`. Nothing recorded from an original is in the repo.

- **Machine 1:** all 20 sounds are passed by ear.
- **Machine 2:** all 17 are passed by ear, both snares among them. They were passed with the machine's steps and filters in them, and [the plug-in plays them so](#how-it-came-out).
- **To replace a sound:** `scripts/drum82_sounds.py` copies the files and writes the list of sources.

What is already in the files, and what the plug-in adds:

| Step | Finished files, machine 1 | Finished files, machine 2 | In Drum-82 |
|---|---|---|---|
| 8-bit companded values | yes | yes | stored as those 8 bits, one file a sound at its own clock |
| Held steps, with their mirror images | no | yes | made at the tuned clock, band-limited (`stairs`) |
| Filter of the card or voice | no | yes | made in the plug-in. Machine 1: dark for bass and toms, bright for the rest. For congas, claves, cowbell and timbale bright is a guess, as the manual doesn't have those cards |
| Closed hi-hat | a sound of its own, at its own length | faded | machine 1: no fade. Machine 2: held for 5.6 ms, then the fade HIHAT DECAY sets, from 10 to 100 ms |
| Loudness | every file is as loud as it can be, so they say nothing about each other | the same | each memory fills its 8 bits, as in the originals; how loud the drums are against each other is set by our starting levels and patches |
| Output stage | a clean cut near 12 kHz | yes | machine 2: 15.9 kHz |

So the plug-in starts from the values in the memory, not from the finished files, and nothing is applied twice. The sounds project has exported them for machine 1, and that export, decoded and played at 24 kHz, matches its finished files within −136 dB. Machine 2's have the same form, each at its own clock. Some recordings stop short, the high conga at −26 dB, so each voice fades over its last 3 ms.

**One thing changes from the files that were passed by ear.** The files of machine 1 have neither held steps nor the card's filter. In the plug-in they get both. On snare, hats, cymbals and percussion that takes away 4 dB at 8 to 10 kHz and adds the steps' mirror images above 12 kHz;
the bass drum and toms lose 4 dB at 10 kHz. All of them come out duller. Dean compared both blind on 29 December 2026, in three short beats and one check with the same sound on both sides, and heard no difference in any, so the circuit stays as the original has it.
He listened to the beats only: a difference on a drum by itself isn't ruled out.

Machine 1's 20 sounds take 135 kB, machine 2's 14 take 118.

## How it is built

A voice for each sound: memory → steps at the tuned clock, at twice the host's rate → filter → level → pan. A stroke restarts its own voice and fades the others that share its card in 3 ms. Settings are one `settings!` table with a block for each machine; the pattern rows are as in Drum-80.

Machine 1 can be released without machine 2. It then already has `machine`, fixed at 1 and hidden, all pattern rows and all 16 outputs, so its patches name their machine and a host's channels stay as they are. Only machine 2's own parameters come later; missing in a saved project, they load at their defaults.

## How it came out

| Checked | Wanted | Found |
|---|---|---|
| Clock and pitch at −12, 0 and +12 semitones | within 1 cent | yes |
| What folds back from above the host's rate | under −70 dB | −90.8 dB at worst |
| Machine 1 at 0 semitones, without the card's filter and the droop of held steps, against the finished files, in third octaves from 100 Hz to 10 kHz | within 0.5 dB | 18 of 20 sounds. The kick is 0.57 dB off near 5 kHz, where it has little, and the high clave 0.76 dB |
| Machine 2, its whole chain, against the finished files, over all pitches and moments | loudness within 3 % | 15 of 17 sounds: snares, sidestick, claps, cowbell and crash within 1 %, bass drum, hi-hats and ride within 1.5, high and middle tom, congas and cabasa within 2.6. The tambourine is 4 % off and the low tom 5.7, whose file stops 47 ms sooner |
| Machine 2's moving filter | as in the files that were passed | its corner stays for half a millisecond at a time, as in the sound project's model. Moved every 0.08 ms, nearer to the circuit, it let the beater of the bass drum through 3 dB louder in the first 2 ms, and the loudness was 5.7 % off instead of 1.0 |
| Moving the switch while every drum sounds, at any point of a wave | no jump larger than the drums' own; the old machine silent after 20 ms; no voice left | yes |
| Switch there and back, saved project, patch of the other machine, Init | every setting of the hidden machine unchanged | yes |
| A fader picked up on machine 1, moved on 2, touched again on 1 | no jump | yes |
| Swing at 50 % | each step on the same sample as without swing | yes |
| CPU, every sound on every step, one core of an M5 Pro | under 5 % | 1.9 to 2.7 % on either machine, by how busy the Mac is; with separate outputs 3.5 to 5.4 %. At rest 0.3 % |
| Patches | −23 to −19 LUFS like Drum-80, true peak under −1.5 dBTP | −22.0 to −20.9 LUFS, −1.8 dBTP at most |
| Apple's, Steinberg's and CLAP's validators, and pluginval at its strictest | pass | yes, as an Audio Unit, VST3 and CLAP on Apple silicon |

The two that miss 0.5 dB both start at a high value of the memory at once: the kick at 0.44 of its peak, the clave at 0.76. A finished file has no lead-in, so the edge of that first step is cut there and whole in the plug-in.

## Not known

- Which clock a DMX left the factory at. The trimmers reach the captures' 24 kHz on every card but the snare's, whose lowest is 31 kHz, so a real snare may sit about 4 semitones above ours. One unit sampled in 1994 had it 1.31 times faster, which is 31 kHz. Our 0 is the sound that was passed by ear.
- Whether every DMX fades bass and toms as MAME reads the jumpers. The scan of the service manual is too rough to check it.
- How either machine sounds at other tunings: no recording of one was available. The circuit values decide.

## Sources

1. Oberheim, [DMX owner's manual](https://archive.org/details/synthmanual-oberheim-dmx-owners-manual), 3rd edition, June 1982: picture of the panel, voices (p. 16), swing (p. 9), specifications (p. 32).
2. Linn Electronics, [LinnDrum operating instructions](https://archive.org/details/synthmanual-linndrum-owners-manual): sounds and tuning (p. 1), patterns, timing (p. 8 to 11), outputs (p. 20).
3. Linn Electronics, [LinnDrum service notes](https://archive.org/details/synthmanual-linndrum-service-notes): the three sound circuits.
4. Oberheim, [DMX service manual](https://archive.org/details/Oberheim_DMX_Service_Manual); differences between cards in [electrongate's list](http://www.electrongate.com/dmxfiles/dmxcards.html).
5. MAME's drivers and panel layouts, read for circuit values and positions; no code is taken from them: [dmx.cpp](https://github.com/mamedev/mame/blob/master/src/mame/oberheim/dmx.cpp), [linndrum.cpp](https://github.com/mamedev/mame/blob/master/src/mame/linn/linndrum.cpp).
