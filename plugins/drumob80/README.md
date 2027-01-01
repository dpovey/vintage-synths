# Drum-Ob80

A drum machine of short 8-bit recordings on ten voice cards, with a sixteen-step pattern. It is based on the Oberheim DMX.
Nothing in it was recorded from one: the sounds are [our own and from free recordings of real drums](SOURCES.md). [Drum-L82](../druml82/README.md), after the LinnDrum, plays its own sounds and circuits in the same way.

![A black panel with thin blue lines between wooden sides, ten faders over three rows of drum buttons, a red display and a keypad](../../demo/drumob80.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/drumob80/), or [hear every kit](../../demo/drumob80-presets.m4a). Bindings, effects and scripts work [the same in every synth](../../docs/using.md).

## Play it

From a keyboard, pads or an electronic kit, by General MIDI's drum notes:

| Notes (C1 is 36) | Drum |
|---|---|
| 35, **36** | Bass |
| **38**, 40 | Snare |
| **37** | Rimshot |
| **39** | Claps |
| 22, **42** | Closed hi-hat |
| **44** | Accented hi-hat |
| 26, **46** | Open hi-hat |
| **50**, **48**, **47** | Toms 1, 2 and 3 |
| **45**, **43** or 58, **41** | Toms 4, 5 and 6 |
| **51**, 53, 59 | Ride |
| **49**, 52, 55, 57 | Crash |
| **54** | Tambourine |
| **56** | Cowbell |
| **70**, 69, 82 | Shaker |
| **62**, 63 and **64** | High and low conga |
| **75**, 76 and **77** | High and low clave |
| **65**, 66 | Timbale |

- **Velocity** changes how loud a drum is and nothing else, as on the original: 64 is 12 dB below 127, and 100 is 4 dB below.
- **Cymbal choke:** squeezing a cymbal pad that sends aftertouch for its note stops the cymbal or the hi-hat.
- **C0 (24)** runs the pattern while you hold it, and **C#0 (25)** asks for a fill.

The buttons on the panel play too. Bass, snare, ride, tambourine and shaker have two or three for the same drum, soft to loud; when you play that drum from a keyboard the one nearest to your velocity lights.

**Drums in one column of buttons share a card and stop each other**, which is part of how the machine grooves: the three hi-hats, toms 1 to 3, toms 4 to 6, ride and crash, tambourine and rimshot, shaker and claps, cowbell and claves, congas and timbale.
To let them ring, set SAME CARD to RINGS. The hi-hats still stop each other.

## Write a pattern

![The pattern drawer open: a row of steps for each drum](../../demo/drumob80-pattern.png)

1. Push a drum's button. The sixteen lamps along the front now show its steps. Toms 2, 4 and 6 and the low clave have no row of their own:
   their buttons show the row of tom 1, 3 or 5, or of the high clave, and that is the drum a step there plays.
2. Click a lamp to put a stroke there or take it out. It works while the pattern plays.
3. OPEN PATTERN shows all rows at once. Strokes under ACCENT are louder, and the closed hi-hat then plays its accented sound.

| Control | What it does |
|---|---|
| PLAY/STOP | runs the pattern; while the song plays, it goes by the song's tempo and position, otherwise by TEMPO |
| START BY | SONG: the pattern also runs whenever the song plays |
| SWING | how late every second note comes: 50 % is straight, 66 % an exact triplet |
| SWING NOTE | whether eighths or sixteenths swing |
| QUANTIZE | how long a step is: 1/8T is an eighth triplet, 1/16T a sixteenth triplet, 1/16 a sixteenth, 1/32 a thirty-second |
| LAST | how many steps a bar has: drag it, 1 to 16 |
| WRITE | the pattern you see and write: A, B or the fill |
| VARY | plays A, B, or both in turn, bar by bar |
| FILL EVERY | makes the last of every 16, 12, 8, 4 or 2 bars the fill |
| FILL | makes the next bar the fill |

CLEAR in the drawer empties the pattern you are writing and asks for a second push. Patterns are saved with the project and in patches. Loading a patch replaces all three and stops the pattern, but leaves START BY and OUTPUTS where they are.

In a script a row is text, a letter for each step: `scripts/synth set a_bass="x...x...x...x..." a_closed="x.x.x.x.x.x.x.x."`. `a_` is A, `b_` B and `f_` the fill.

## Tune it

TUNE changes how fast a card's values are read, an octave down to an octave up. As on the original, a drum tuned down gets longer, darker and grainier. Drums on one card are tuned together.

The keypad types a patch's number, two digits, and `<` and `>` step through the patches.

## Separate outputs

Drum-Ob80 has a stereo output for the mix and sixteen more: bass, snare, rimshot, hi-hat, high, mid and low tom, ride, crash, claps, shaker, tambourine, cowbell, claves, congas and timbale. Toms 1 and 2 are the high tom's, 3 and 4 the mid tom's, 5 and 6 the low tom's.
In Logic, add it as a multi-output instrument, then set OUTPUTS to APART. Each drum then leaves the mix and goes to its own output, after its level but before its pan, VOLUME and the effects.

**With an ordinary stereo instrument, or in the app, APART is silent**: nothing is connected to the other outputs. This has been tried in our test host, not yet in Logic.

## Launchkey 61

Faders 1 to 8 are bass, snare, hi-hat, toms 1 to 3, toms 4 to 6, cymbal, perc 1 and perc 2, and the knobs are the TUNE of the same eight. The ninth fader is VOLUME. The sixteen pads play notes 36 to 51, a full kit. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).
The MK2's PLAY and STOP turn PLAY/STOP on and off. Its loop button asks for a fill; REWIND and FAST FORWARD load the patch before and the next.

## What differs from the original

- **Sounds:** each was fitted to measurements of the original's, and none is a copy. The DMX held bass, snare, hi-hat, six toms, ride, crash, tambourine, rimshot, shaker and claps. PERC 3 and PERC 4 are ours, for cowbell, claves, congas and timbale.
- **Tuning** goes further: a DMX's trimmers, under its lid, reach about half an octave.
- **One pattern** of sixteen steps with accents for a whole step, in place of the original's memories, songs, and recording by playing along. A loud and a soft stroke of different drums on one step can come from a host's notes, not from the pattern.
- **Separate outputs** come after the faders and go by drum; the DMX's came before them and went by card.
- **Added:** panning, which the original had fixed; START BY, FILL EVERY, choosing whether drums on a card cut each other off, and the effects.
- **Left out:** the metronome, tape and sync sockets, and the DMX's own fade of bass and toms, because our sounds were matched without it.
- Pitch wheel and mod wheel do nothing.

How it works, with the measurements: [design](../../notes/sampled-drums.md). Where the numbers come from: [findings](../../notes/findings.md#drum-ob80-and-drum-l82-based-on-the-oberheim-dmx-and-the-linn-linndrum).
