# Drum-L82

A drum machine of short 8-bit recordings with a mixer, and a sixteen-step pattern. It is based on the LinnDrum.
Nothing in it was recorded from one: the sounds are [our own and from free recordings of real drums](SOURCES.md). [Drum-Ob80](../drumob80/README.md), after the Oberheim DMX, plays its own sounds and circuits in the same way.

![A dark speckled panel between light wooden ends, with salmon outlines around the drum buttons, seven tuning knobs and a mixer of fifteen sliders](../../demo/druml82.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/druml82/), or [hear every kit](../../demo/druml82-presets.m4a). Bindings, effects and scripts work [the same in every synth](../../docs/using.md).

## Play it

From a keyboard, pads or an electronic kit, by General MIDI's drum notes:

| Notes (C1 is 36) | Drum |
|---|---|
| 35, **36** | Bass |
| **38**, 40 | Snare |
| **37** | Sidestick |
| **39** | Claps |
| 22, **42**, 44 | Closed hihat |
| 26, **46** | Open hihat |
| **50**, 48 | High tom |
| **47**, 45 | Mid tom |
| **43**, 41, 58 | Low tom |
| **51**, 53, 59 | Ride |
| **49**, 52, 55, 57 | Crash |
| **54** | Tambourine |
| **56** | Cowbell |
| **70**, 69, 82 | Cabasa |
| **62**, 63 and **64** | High and low conga |

- **Velocity** changes how loud a drum is and nothing else, as on the original: 64 is 12 dB below 127, and 100 is 4 dB below.
- **Cymbal choke:** squeezing a cymbal pad that sends aftertouch for its note stops the cymbal or the hihat.
- **C0 (24)** runs the pattern while you hold it, and **C#0 (25)** asks for a fill.

The buttons on the panel play too. Those that share a drum strike it soft to loud, and when you play that drum from a keyboard the one nearest to your velocity lights. PERC turns the upper row into the drums printed above it, until you push it again.

**Drums that share a circuit stop each other**, which is part of how the machine grooves: the hihats; snare and sidestick; all toms and congas.
To let them ring, set CUT OFF to RINGS. The hihats still stop each other, and so do the two snare chips.

## Write a pattern

![The pattern drawer open: a row of steps for each drum](../../demo/druml82-pattern.png)

1. Push a drum's button. The sixteen lamps along the front now show its steps.
2. Click a lamp to put a stroke there or take it out. It works while the pattern plays.
3. OPEN PATTERN shows all rows at once. Strokes under ACCENT are louder.

| Control | What it does |
|---|---|
| PLAY/STOP | runs the pattern; while the song plays, it goes by the song's tempo and position, otherwise by TEMPO |
| START BY | SONG: the pattern also runs whenever the song plays |
| SHUFFLE | how late every second note comes: A is straight, E an exact triplet, F later still |
| SHUFFLES | whether eighths or sixteenths swing |
| STEP LENGTH | how long a step is: 1/8T is an eighth triplet, 1/16T a sixteenth triplet, 1/16 a sixteenth, 1/32 a thirty-second |
| LAST | how many steps a bar has: drag it, 1 to 16 |
| WRITE | the pattern you see and write: A, B or the fill |
| VARY | plays A, B, or both in turn, bar by bar |
| FILL EVERY | makes the last of every 16, 12, 8, 4 or 2 bars the fill |
| FILL | makes the next bar the fill |

CLEAR in the drawer empties the pattern you are writing and asks for a second push. Patterns are saved with the project and in patches. Loading a patch replaces all three and stops the pattern, but leaves START BY and OUTPUTS where they are.

In a script a row is text, a letter for each step: `scripts/synth set a_bass="x...x...x...x..." a_closed="x.x.x.x.x.x.x.x."`. `a_` is A, `b_` B and `f_` the fill.

## Tune it

TUNE changes how fast a drum's values are read, an octave down to an octave up. As on the original, a drum tuned down gets longer, darker and grainier. Snare, toms and congas have a knob each, and the sidestick goes with the snare.
TUNE under OTHERS moves all the rest at once, which on the original is a trimmer inside. HIHAT DECAY sets how long the closed hihat lasts.

SNARE CHIP picks one of two snares, as owners of a LinnDrum could swap the chip that held it. **1** has more top and stops a little sooner; **2** has more midrange and rings slightly longer.
Patches save the choice. If you move it while the snare sounds, the next stroke has the new one. TUNE, level, pan and output are the same for both.

The arrows beside the display step through the patches.

## Separate outputs

Drum-L82 has a stereo output for the mix and fourteen more: bass, snare, sidestick, hihat, high, mid and low tom, ride, crash, claps, cabasa, tambourine, cowbell and congas.
In Logic, add it as a multi-output instrument, then set OUTPUTS to APART. Each drum then leaves the mix and goes to its own output, after its level but before its pan, VOLUME and the effects.

**With an ordinary stereo instrument, or in the app, APART is silent**: nothing is connected to the other outputs. This has been tried in our test host, not yet in Logic.

## Launchkey 61

Faders 1 to 8 are bass, snare, hihat, claps, high, mid and low tom, and crash. The knobs are TUNE of snare, high, mid and low tom, high and low conga, then HIHAT DECAY and TUNE of the others. The ninth fader is VOLUME. The sixteen pads play notes 36 to 51, a full kit. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).
The MK2's PLAY and STOP turn PLAY/STOP on and off. Its loop button asks for a fill; REWIND and FAST FORWARD load the patch before and the next.

## What differs from the original

- **Sounds:** each was fitted to measurements of the original's, and none is a copy. They are the LinnDrum's fifteen drums. Snare chip 1 follows the snare that two published sets of recordings have, chip 2 one from another LinnDrum.
- **Tuning** goes further than the original's knobs, which reach about an octave in all.
- **One pattern** of sixteen steps with accents for a whole step, in place of the original's memories, songs, and recording by playing along. A loud and a soft stroke of different drums on one step can come from a host's notes, not from the pattern.
- **Shuffle** has the six settings of the Oberheim DMX, 50 to 71 %. The LinnDrum's manual gives no figures for its own.
- **Added:** START BY, FILL EVERY, choosing whether drums cut each other off, and the effects.
- **Left out:** the metronome, tape and sync sockets.
- Pitch wheel and mod wheel do nothing.

How it works, with the measurements: [design](../../notes/sampled-drums.md). Where the numbers come from: [findings](../../notes/findings.md#drum-ob80-and-drum-l82-based-on-the-oberheim-dmx-and-the-linn-linndrum).
