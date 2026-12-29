# Drum-82

Two drum machines of short 8-bit recordings, with one sixteen-step pattern to play either. Machine 1 is based on the Oberheim DMX, machine 2 on the LinnDrum. A switch changes the sounds, the controls and the whole panel.
Nothing in it was recorded from either machine: the sounds are [our own and from free recordings of real drums](SOURCES.md).

![Machine 1: a black panel with thin blue lines between wooden sides, ten faders over three rows of drum buttons, a red display and a keypad](../../demo/drum82.png)

![Machine 2: a dark speckled panel between light wooden ends, with salmon outlines around the drum buttons, seven tuning knobs and a mixer of fifteen sliders](../../demo/drum82-2.png)

[Hear every kit](../../demo/drum82-presets.m4a). Bindings, effects and scripts work [the same in every synth](../../docs/using.md).

## Two machines

MACHINE at the top right picks one. The pattern, its tempo and swing, VOLUME, the outputs and the effects are shared, so a rhythm goes on when you move the switch, on the other machine's drums. Each machine keeps its own levels, pans and tuning, and
a project saves both. A drum that still sounds fades within 10 ms.

A patch is made for one machine and turns the switch to it. It leaves the other machine's mix and tuning as they are. Init resets the machine you see.

## Play it

From a keyboard, pads or an electronic kit, by General MIDI's drum notes:

| Notes (C1 is 36) | Machine 1 | Machine 2 |
|---|---|---|
| 35, **36** | Bass | Bass |
| **38**, 40 | Snare | Snare |
| **37** | Rim shot | Sidestick |
| **39** | Claps | Claps |
| 22, **42** | Closed hi-hat | Closed hi-hat |
| **44** | Accented hi-hat | Closed hi-hat |
| 26, **46** | Open hi-hat | Open hi-hat |
| **50**, **48**, **47** | Toms 1, 2 and 3 | High, high and mid tom |
| **45**, **43** or 58, **41** | Toms 4, 5 and 6 | Mid, low and low tom |
| **51**, 53, 59 | Ride | Ride |
| **49**, 52, 55, 57 | Crash | Crash |
| **54** | Tambourine | Tambourine |
| **56** | Cowbell | Cowbell |
| **70**, 69, 82 | Shaker | Cabasa |
| **62**, 63 | High conga | High conga |
| **64** | Low conga | Low conga |
| **75**, 76 and **77** | High and low clave | nothing |
| **65**, 66 | Timbale | nothing |

- **Velocity** changes how loud a drum is and nothing else, as on the originals: 64 is 12 dB below 127, and 100 is 4 dB below.
- **Cymbal choke:** squeezing a cymbal pad that sends aftertouch for its note stops the cymbal or the hi-hat.
- **C0 (24)** runs the pattern while you hold it, and **C#0 (25)** asks for a fill.

The buttons on the panel play too. Those with numbers are the same drum, soft to loud. On machine 2, PERC turns the upper row into the drums printed above it, until you push it again.

### What stops what

Drums that share a circuit cut each other off, which is part of how these machines groove.

| Machine | Drums that stop each other |
|---|---|
| 1 | those in one column of buttons: the three hi-hats, toms 1 to 3, toms 4 to 6, ride and crash, tambourine and rim shot, shaker and claps, cowbell and claves, congas and timbale |
| 2 | the hi-hats; snare and sidestick; all toms and congas |

To let them ring, set SAME CARD on machine 1, or CUT OFF on machine 2, to RINGS. The hi-hats still stop each other, and so do the two snare chips.

## Write a pattern

![Machine 1 with its pattern drawer open: a row of steps for each drum](../../demo/drum82-pattern.png)

1. Push a drum's button. The sixteen lamps along the front now show its steps.
2. Click a lamp to put a stroke there or take it out. It works while the pattern plays.
3. OPEN PATTERN shows all rows at once. Strokes under ACCENT are louder; machine 1's closed hi-hat then plays its accented sound.

The pattern goes by drum, not by machine. Rows that only the other machine can play are dim, and keep their strokes.

| Machine 1 | Machine 2 | What it does |
|---|---|---|
| PLAY/STOP | PLAY/STOP | runs the pattern; while the song plays, it goes by the song's tempo and position, otherwise by TEMPO |
| START BY | START BY | SONG: the pattern also runs whenever the song plays |
| SWING | SHUFFLE | how late every second note comes: 50 % or A is straight, 66 % or E an exact triplet |
| SWING NOTE | SHUFFLES | whether eighths or sixteenths swing |
| QUANTIZE | STEP LENGTH | how long a step is: 1/8T is an eighth triplet, 1/16T a sixteenth triplet, 1/16 a sixteenth, 1/32 a thirty-second |
| LAST | LAST | how many steps a bar has: drag it, 1 to 16 |
| WRITE | WRITE | the pattern you see and write: A, B or the fill |
| VARY | VARY | plays A, B, or both in turn, bar by bar |
| FILL EVERY | FILL EVERY | makes the last of every 16, 12, 8, 4 or 2 bars the fill |
| FILL | FILL | makes the next bar the fill |

CLEAR in the drawer empties the pattern you are writing and asks for a second push. Patterns are saved with the project and in patches. Loading a patch replaces all three and stops the pattern, but leaves START BY and OUTPUTS where they are.

In a script a row is text, a letter for each step: `scripts/synth set a_bass="x...x...x...x..." a_closed="x.x.x.x.x.x.x.x."`. `a_` is A, `b_` B and `f_` the fill.

## Tune it

TUNE changes how fast a drum's values are read, an octave down to an octave up. As on the originals, a drum tuned down gets longer, darker and grainier. Drums on one card of machine 1 are tuned together.
Machine 2 has a knob for each drum the LinnDrum had one for, and the sidestick goes with the snare; TUNE under OTHERS moves all the rest at once, which on the original is a trimmer inside. HIHAT DECAY sets how long its closed hi-hat lasts.

SNARE CHIP on machine 2 picks one of two snares, as owners of a LinnDrum could swap the chip that held it. **1** has more top and stops a little sooner; **2** has more midrange and rings slightly longer.
Patches save the choice. If you move it while the snare sounds, the next stroke has the new one. TUNE, level, pan and output are the same for both.

On machine 1 the keypad types a patch's number, two digits, and `<` and `>` step through the patches. On machine 2 the arrows beside the display do.

## Separate outputs

Drum-82 has a stereo output for the mix and sixteen more, one for each drum: bass, snare, rim shot, hi-hat, high, mid and low tom, ride, crash, claps, shaker, tambourine, cowbell, claves, congas and timbale. A drum has the same output on both machines.
In Logic, add it as a multi-output instrument, then set OUTPUTS to APART. Each drum then leaves the mix and goes to its own output, after its level but before its pan, VOLUME and the effects.

**With an ordinary stereo instrument, or in the app, APART is silent**: nothing is connected to the other outputs. This has been tried in our test host, not yet in Logic.

## Launchkey 61

The faders and knobs are those of the machine you see. After you move the switch, each waits until it reaches the new value.

| | Faders 1 to 8 | Knobs |
|---|---|---|
| Machine 1 | bass, snare, hi-hat, toms 1 to 3, toms 4 to 6, cymbal, perc 1, perc 2 | TUNE of the same eight |
| Machine 2 | bass, snare, hi-hat, claps, high, mid and low tom, crash | TUNE of snare, high, mid and low tom, high and low conga; HIHAT DECAY; TUNE of the others |

The ninth fader is VOLUME. The sixteen pads play notes 36 to 51, a full kit on either machine.

## What differs from the originals

- **Sounds:** each was fitted to measurements of the original's, and none is a copy. The DMX held bass, snare, hi-hat, six toms, ride, crash, tambourine, rim shot, shaker and claps. PERC 3 and PERC 4 are ours, for cowbell, claves, congas and timbale.
  Machine 2 has the LinnDrum's fifteen drums. Snare chip 1 follows the snare that two published sets of recordings have, chip 2 one from another LinnDrum.
- **Tuning** goes further than on either: a DMX's trimmers, under its lid, reach about half an octave, and the LinnDrum's knobs about an octave in all.
- **One pattern** of sixteen steps with accents for a whole step, in place of the originals' memories, songs, and recording by playing along. A loud and a soft stroke of different drums on one step can come from a host's notes, not from the pattern.
- **Swing** has the DMX's six settings on both. The LinnDrum's manual gives no figures for its own.
- **Separate outputs** come after the faders and go by drum; the DMX's came before them and went by card.
- **Added:** panning on machine 1, whose original had it fixed; START BY, FILL EVERY, choosing whether drums cut each other off, and the effects.
- **Left out:** the metronome, tape and sync sockets, and the DMX's own fade of bass and toms, because our sounds were matched without it.
- Pitch wheel and mod wheel do nothing.

How it works, with the measurements: [design](../../notes/drum82.md). Where the numbers come from: [findings](../../notes/findings.md#drum-82-based-on-the-oberheim-dmx-and-the-linn-linndrum).
