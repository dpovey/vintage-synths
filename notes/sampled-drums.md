# Drum-Ob80 and Drum-L82: sampled drum machines on one engine

Design and measurements, 29 December 2026, for whoever changes either plug-in or `synth-kit`, the engine they share. Drum-Ob80 is based on the Oberheim DMX (1980), Drum-L82 on the LinnDrum (1982).

[Interactive diagram](sampled-drums-flow.html): what each original does at each point, and what the plug-ins do (download it and open it in a browser).

![Drum-Ob80: a black panel with thin blue lines between wooden sides, ten faders over three rows of drum buttons, a red display and a keypad](../demo/drumob80.png)

![Drum-L82: a dark speckled panel between light wooden ends, with salmon outlines around the drum buttons, seven tuning knobs and a mixer of fifteen sliders](../demo/druml82.png)

Both panels are 1240 × 690 points. The proportions come from the DMX manual's picture [1] and the CC0 panel layouts in MAME [5]. No maker's name, logo or model name is on either.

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
| One plug-in or two? | Two, each with its own sounds, controls, patches and panel, on one engine | A first version had both in one plug-in with a switch. It needed a shared pattern, rules for what a patch or Init does to the hidden machine, and two sets of controller bindings; two plug-ins need none of that |
| What do they share in code? | The voice, the circuits, the pattern's settings and the look's drawer and lamps | A sound is data: its memory, clock, circuits, what it stops, its key and output |
| How is a drum tuned? | TUNE moves the clock. The memory's values are held as steps at that clock, then filtered | As in both originals: tuned down, a drum gets longer, darker and grainier. The filter stays where it is, so it isn't only a slower recording |
| How far? | 12 semitones either way, 0 in the middle | Wider than either original; the manual says where theirs ended |
| What has a TUNE? | Drum-Ob80: each card. Drum-L82: the six drums that have a knob, and one trimmer for the shared clock | As in the originals. Shaker and claps can't be tuned apart, nor could they be |
| More drums than a DMX? | Two more cards, PERC 3 (cowbell, two claves) and PERC 4 (two congas, timbale) | We have those sounds. Changing cards in a slot, as owners did, would hide some of them. PERC 3 takes the metronome fader's place |
| What cuts what off? | A switch, SAME CARD on Drum-Ob80 and CUT OFF on Drum-L82: CUTS as in the table above, or RINGS, where only the hi-hats and the two snare chips do | Sharing a card is part of how these machines groove, but is a nuisance when a shaker stops the claps |
| Velocity? | 40 log (velocity / 127) dB, level only | 64 is 12 dB down, the LinnDrum's soft button; 100 is 4 dB down. In both originals loudness changes the level and not the tone |
| Which snare on Drum-L82? | SNARE CHIP, 1 or 2; 1 to start with. A ringing snare keeps its chip, and the next stroke has the new one | The recordings we have of LinnDrums hold two different snares, as owners could swap the chip. Taken at the stroke, an automated change can't click |
| Pattern loudness? | A plain step is velocity 100; a step on the accent row is 127, and on Drum-Ob80 the closed hat then plays its ACCENT sound | One accent row, as in Drum-R80 |
| Hi-hat keys? | 42 closed, 44 accent (closed on Drum-L82), 46 open | General MIDI's pedal hat has no other use here |
| Separate outputs? | One more stereo output for each drum, 16 on Drum-Ob80 and 14 on Drum-L82, when OUTPUTS is on APART; after the level, before the pan. [The table below](#the-drums) says which drums share one | As in Drum-R80, not as in the originals, whose outputs come before the faders. By drum and not by card, so claps and shaker can be mixed apart. The plug-in format we use allows 16 |
| Pan on Drum-Ob80? | Trimmers, which start where the DMX's resistors put each card | The original's stereo picture, but movable |
| Swing? | The six settings above, for steps of 1/16 and 1/32; triplets stay even. Drum-Ob80 prints them as percentages, Drum-L82 as A to F | It is the shared step clock's swing, which Drum-K79 uses too |
| Pattern? | A, B and fill, 16 steps; a row of accents, and 18 drums on Drum-Ob80 or 16 on Drum-L82 | Drum-R80's grid, so one grid to learn. A 2-bar pattern is A and B in turn |
| The keypad of Drum-Ob80? | Types a patch's number; `<` and `>` step through the patches | It chose sequences on the original |
| PERC on Drum-L82? | The upper row of buttons plays the percussion printed above it, until PERC is pressed again | As on the original. It changes the buttons only, no sound or setting |

**Left out:** recording a pattern by playing it, songs, tape, the metronome, and swing for some drums only; a host does these better. Also sounds loaded by the user, and:

- **Loudness for each drum's own step.** Both originals have it. Here an accented step raises every drum on it, so a loud and soft hi-hat under a steady bass drum can't be written in the pattern; a host's notes can. Three states a step would add a parameter for each row. They can come later without changing a saved project.
- **The DMX's fade of bass and toms.** The sounds were shaped to captures of the bare chips and passed by ear without it. With it they would be 31 dB (bass) and 15 dB (toms) lower after 0.1 s.

**Not from either maker:** the originals' factory patterns. All rhythms are ours.

## The drums

One table decides what a key, a row and an output play. Rows are in the drawer's order, after the accents.

| Row | Key | Drum-Ob80 (card) | Drum-L82 (channel) | Output |
|---|---|---|---|---|
| Bass | 36 | Bass (BASS) | Bass | Bass |
| Snare | 38 | Snare (SNARE) | Snare, chip 1 or 2 | Snare |
| Rimshot, sidestick | 37 | Rimshot (PERC 1) | Sidestick | Rimshot, Sidestick |
| Claps | 39 | Claps (PERC 2) | Claps | Claps |
| Closed hat | 42 | Closed; accent on an accented step (HI-HAT) | Closed | Hi-Hat |
| Open hat | 46 | Open (HI-HAT) | Open | Hi-Hat |
| Low tom | 43 | Tom 5 (TOMS) | Low tom | Lo Tom |
| Mid tom | 47 | Tom 3 (TOMS) | Mid tom | Mid Tom |
| High tom | 50 | Tom 1 (TOMS) | High tom | Hi Tom |
| Ride | 51 | Ride (CYMBAL) | Ride | Ride |
| Crash | 49 | Crash (CYMBAL) | Crash | Crash |
| Cowbell | 56 | Cowbell (PERC 3) | Cowbell | Cowbell |
| Shaker, cabasa | 70 | Shaker (PERC 2) | Cabasa | Shaker, Cabasa |
| Tambourine | 54 | Tambourine (PERC 1) | Tambourine | Tambourine |
| Low conga | 64 | Low conga (PERC 4) | Low conga | Congas |
| High conga | 62 | High conga (PERC 4) | High conga | Congas |
| Clave | 75 | High clave (PERC 3) | nothing | Claves |
| Timbale | 65 | Timbale (PERC 4) | nothing | Timbale |
| keys only | 44, 48, 45, 41, 77 | Accent hat, toms 2, 4 and 6, low clave | 44 closed hat, 48 high, 45 mid and 41 low tom, 77 nothing | their drum's |

The DMX makes its six toms from three recordings, two buttons sharing one at another clock. So does Drum-Ob80: toms 2 and 3 are tom 1 at a clock 2.8 and 5.3 semitones lower, and tom 5 is tom 4 at 2.8 lower.

## Controllers

On a Launchkey 61, Drum-Ob80 has the first eight cards and volume on the faders and their TUNE on the knobs. Drum-L82 has bass, snare, hihat, claps, three toms, crash and volume on the faders, and the seven knobs of its
TUNING box and the shared trimmer on the knobs. The 16 pads send notes 36 to 51, a full kit on either.

## The sounds

They come from our own project of free drum sounds: our MIT synthesis and edited CC0 recordings, with source and licence listed for each in the plug-ins' own lists: [Drum-Ob80's](../plugins/drumob80/SOURCES.md) and [Drum-L82's](../plugins/druml82/SOURCES.md). Nothing recorded from an original is in the repo.

- **Drum-Ob80:** all 20 sounds are passed by ear.
- **Drum-L82:** all 17 are passed by ear, both snares among them. They were passed with the machine's steps and filters in them, and [the plug-in plays them so](#how-it-came-out).
- **To replace a sound:** `scripts/kit_sounds.py` copies the files and writes the list of sources.

What is already in the files, and what the plug-in adds:

| Step | Finished files, Drum-Ob80 | Finished files, Drum-L82 | In the plug-ins |
|---|---|---|---|
| 8-bit companded values | yes | yes | stored as those 8 bits, one file a sound at its own clock |
| Held steps, with their mirror images | no | yes | made at the tuned clock, band-limited (`stairs`) |
| Filter of the card or voice | no | yes | made in the plug-in. Drum-Ob80: dark for bass and toms, bright for the rest. For congas, claves, cowbell and timbale bright is a guess, as the manual doesn't have those cards |
| Closed hi-hat | a sound of its own, at its own length | faded | Drum-Ob80: no fade. Drum-L82: held for 5.6 ms, then the fade HIHAT DECAY sets, from 10 to 100 ms |
| Loudness | every file is as loud as it can be, so they say nothing about each other | the same | each memory fills its 8 bits, as in the originals; how loud the drums are against each other is set by our starting levels and patches |
| Output stage | a clean cut near 12 kHz | yes | Drum-L82: 15.9 kHz |

So the plug-in starts from the values in the memory, not from the finished files, and nothing is applied twice. The sounds project exports them. Drum-Ob80's, decoded and played at 24 kHz, match its finished files within −136 dB. Drum-L82's have the same form, each at its own clock. Some recordings stop short, the high conga at −26 dB, so each voice fades over its last 3 ms.

**One thing changes from the files that were passed by ear.** Drum-Ob80's files have neither held steps nor the card's filter. In the plug-in they get both. On snare, hats, cymbals and percussion that takes away 4 dB at 8 to 10 kHz and adds the steps' mirror images above 12 kHz;
the bass drum and toms lose 4 dB at 10 kHz. All of them come out duller. Dean compared both blind on 29 December 2026, in three short beats and one check with the same sound on both sides, and heard no difference in any, so the circuit stays as the original has it.
He listened to the beats only: a difference on a drum by itself isn't ruled out.

Drum-Ob80's 20 sounds take 135 kB, Drum-L82's 14 take 118.

## How it is built

`crates/synth-kit` is the engine. A plug-in gives it a `Machine`, which is a list of sounds in `src/sounds.rs`, and a `Patch` read from its own `settings!` table; the pattern rows are as in Drum-R80.

A voice for each sound: memory → steps at the tuned clock, at twice the host's rate → filter → level → pan. A stroke restarts its own voice and fades the others that share its circuit in 3 ms.

| Part | Where |
|---|---|
| The voice, the filters, what stops what, outputs, pattern | `synth-kit`; its tests play both plug-ins' own lists of sounds |
| The scales of the controls | `settings` in `synth-kit` |
| Steps held at a movable clock, and 8-bit companded values | `stairs` and `companded` in `synth-dsp` |
| Swing | `Drummer::swing` in `synth-dsp`. Without a call it is straight |
| The panels: the lamps, the drawer and the list of patches once, and a drawing for each | `machines.rs` and `draw/machines/` in `synth-panel` |

**A third sampled machine** needs its sounds, a table of settings, a drawing of its panel (a new `Case`) and patches. If it has more than 15 volume controls, 10 tunings or 18 rows, raise the limits at the top of `synth-kit`; for more rows, `ROWS` in `synth-panel`'s `machines.rs` too, whose `Part` also stops at 30 drum buttons.

**Saved projects from Drum-82**, as the version with both was called for a few hours, open as Drum-L82: it has the same Audio Unit code and CLAP ID. Pattern, tempo and swing are kept; the mixer, tuning, HIHAT DECAY, SNARE CHIP and the sidestick and cabasa rows start at their defaults, controllers assigned to a machine's own controls must be assigned again, and one that was set to the DMX plays the LinnDrum. `scripts/bundle.sh druml82 --install` removes `Drum-82.component`: two Audio Units with one code confuse a host.

## How it came out

| Checked | Wanted | Found |
|---|---|---|
| Clock and pitch at −12, 0 and +12 semitones | within 1 cent | yes |
| What folds back from above the host's rate | under −70 dB | −90.8 dB at worst |
| Drum-Ob80 at 0 semitones, without the card's filter and the droop of held steps, against the finished files, in third octaves from 100 Hz to 10 kHz | within 0.5 dB | 18 of 20 sounds. The kick is 0.57 dB off near 5 kHz, where it has little, and the high clave 0.76 dB |
| Drum-L82, its whole chain, against the finished files, over all pitches and moments | loudness within 3 % | 15 of 17 sounds: snares, sidestick, claps, cowbell and crash within 1 %, bass drum, hi-hats and ride within 1.5, high and middle tom, congas and cabasa within 2.6. The tambourine is 4 % off and the low tom 5.7, whose file stops 47 ms sooner |
| Drum-L82's moving filter | as in the files that were passed | its corner stays for half a millisecond at a time, as in the sound project's model. Moved every 0.08 ms, nearer to the circuit, it let the beater of the bass drum through 3 dB louder in the first 2 ms, and the loudness was 5.7 % off instead of 1.0 |
| Every patch, and every key from 35 to 82 at two velocities, against the version with both machines in one | the same samples | yes |
| Swing at 50 % | each step on the same sample as without swing | yes |
| CPU, every sound on every step, one core of an M5 Pro | under 5 % | 1.9 to 2.7 % on either, by how busy the Mac is; with separate outputs 3.5 to 5.4 %. At rest 0.3 % |
| Patches | −23 to −19 LUFS like Drum-R80, true peak under −1.5 dBTP | −22.0 to −20.9 LUFS, −1.8 dBTP at most |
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
