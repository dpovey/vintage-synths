# Drum-R81

A drum machine with a sixteen-step pattern, based on the Roland TR-606 of 1981. All seven drums play from the original's circuits, calculated part by part. Only the length of the pulse that strikes them was read from a recording.
**How long the open hi-hat sounds goes by the tempo,** as in the original: each tick of the clock shortens it a little, so it lasts about a beat.

![A brushed silver panel: eight knobs on a dark plate, a row of buttons for the pattern, two buttons for each of seven drums, and sixteen large step buttons with a red lamp above each](../../demo/drumr81.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/drumr81/), or [hear every patch](../../demo/drumr81-presets.m4a). Bindings, effects and scripts work [the same in every synth](../../docs/using.md).

## Play it

From a keyboard, pads or an electronic kit, by General MIDI's notes:

| Notes (C1 is 36) | Drum |
|---|---|
| 35, **36** | Bass drum |
| **38**, 40 | Snare |
| 41, **43**, 45, 58 | Low tom |
| 47, **48**, 50 | Hi tom |
| **49**, 51, 52, 53, 55, 57, 59 | Cymbal |
| 26, **46** | Open hi-hat |
| 22, **42**, 44 | Closed hi-hat |

- **Velocity:** 64 plays like a plain step. From there up to 127 it reaches the accent that ACCENT sets. Below 64 the drum only gets quieter, which the original can't do.
- **The closed hi-hat** ends the open one.
- **Cymbal choke:** squeezing a cymbal pad that sends aftertouch for its note stops the cymbal or the open hi-hat.
- **C0 (24)** runs the pattern while you hold it, and **C#0 (25)** asks for a fill.

Each drum has two buttons on the panel: the left one is a plain stroke, the right one, with a red line, an accented one.

## Write a pattern

![The pattern drawer open below the panel: a row of sixteen steps for the accents and for each drum](../../demo/drumr81-pattern.png)

1. Push a drum's button. The sixteen lamps now show its steps.
2. Click a step's button to put a stroke there or take it out. It works while the pattern plays.
3. OPEN PATTERN shows all rows at once. Steps in the ACCENT row are louder, for every drum.

| Control | What it does |
|---|---|
| START/STOP | runs the pattern; while the song plays, it goes by the song's tempo and position, otherwise by TEMPO |
| START BY | SONG: the pattern also runs whenever the song plays |
| TEMPO | 40 to 300 beats a minute, and how long the open hi-hat lasts while the song doesn't play |
| ACCENT | how much harder accented steps strike. It is never nothing: even at its lowest an accent is a little louder than a plain step |
| BASS DRUM, SNARE, TOMS, CYMBAL, HI-HAT, VOLUME | how loud each is, and all of it |
| SCALE | how long a step is: 1/8T is an eighth triplet, 1/16T a sixteenth triplet, 1/16 a sixteenth, 1/32 a thirty-second |
| LAST STEP | how many steps a bar has, 1 to 16 |
| WRITE | the pattern you see and write: A, B or the fill |
| VARY | plays A, B, or both in turn, bar by bar |
| FILL EVERY | makes the last of every 16, 12, 8, 4 or 2 bars the fill |
| FILL | makes the next bar the fill |
| QUALITY | FINE calculates the circuits in steps half as long, for up to twice the processor time. A bounce always uses the finest |

CLEAR in the drawer empties the pattern you are writing and asks for a second push. Patterns are saved with the project and in patches. Loading a patch replaces all three and stops the pattern, but leaves START BY and QUALITY where they are.

In a script a row is text, a letter for each step: `scripts/synth set a_bd="x...x...x...x..." a_oh="..x...x...x...x."`. `a_` is A, `b_` B and `f_` the fill.

## Launchkey 61

Faders 1 to 6 are BASS DRUM, SNARE, TOMS, CYMBAL, HI-HAT and VOLUME. The first two knobs are ACCENT and TEMPO. The sixteen pads play notes 36 to 51.
The MK2's PLAY and STOP turn START/STOP on and off; REWIND and FAST FORWARD load the patch before and the next.

## What differs from the original

- **How long the open hi-hat lasts** hangs on how much charge a tick of the clock carries. That is calculated from the drawing and could be off by a factor of two. [How](../../notes/drum-r81.md#what-the-drawing-doesnt-settle).
- **The metal** of cymbal and hi-hats has the tuning that Roland gave it from serial number 148400 on.
- **Added:** softer strokes, patterns A, B and a fill, LAST STEP, START BY, and the effects.
- **Left out:** the original's pattern memory, tracks and tap writing, its sockets for triggers and sync, and the headphones' output.
- Pitch wheel and mod wheel do nothing.
- **Checked against a recording** of one unit: pitches within 8 %, an accented bass drum 9; snare, cymbal and hi-hats within 2.1 dB in thirds of an octave.
- **Nobody has listened to it yet,** nor opened it in Logic.

**What it costs,** on one core of an M5 Pro at 48 kHz: next to nothing while it is silent, 11 to 16 % with the patches' patterns, and up to 22 % with every drum struck eight times a second. Played by hand with every stroke of another loudness, all drums that fast take up to 45 %, and with FINE about 52. FINE in live playing keeps two loudnesses of a drum ringing at once, not four, and so does a host at 88.2 kHz or more without FINE; open hi-hats and cymbals in fast patterns by hand then lose some of their ring. A bounce keeps all. The metal is the dear part.

How it works, with the measurements: [design](../../notes/drum-r81.md). Where the numbers come from: [findings](../../notes/findings.md#drum-r81-based-on-the-roland-tr-606).
