# Drum-R83

A drum machine with a sixteen-step pattern, based on the Roland TR-909. Bass drum, snare, toms, rim shot and hand clap play from the original's circuits, calculated part by part.
**Hi-hats, crash and ride are our own sounds,** because the original's come from recordings in its memory chips, which are Roland's. Ours are made from many calculated tones and noise, in the same 6 bits,
and then go through the original's clock, envelope and filters.

![A pale grey panel: a section of knobs for each drum, the pattern's controls below them, two buttons for each drum, and sixteen lamps along the front](../../demo/drumr83.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/drumr83/), or [hear every kit](../../demo/drumr83-presets.m4a). Bindings, effects and scripts work [the same in every synth](../../docs/using.md).

## Play it

From a keyboard, pads or an electronic kit, by the original's own note numbers and General MIDI's for the rest:

| Notes (C1 is 36) | Drum |
|---|---|
| 35, **36** | Bass drum |
| **38**, 40 | Snare |
| **43**, 41 | Low tom |
| **47**, 45 | Mid tom |
| **50**, 48 | Hi tom |
| **37** | Rim shot |
| **39** | Hand clap |
| 22, **42**, 44 | Closed hi-hat |
| 26, **46** | Open hi-hat |
| **49**, 52, 55, 57 | Crash |
| **51**, 53, 59 | Ride |

- **Velocity:** 64 plays like a plain step. From there up to 127 it reaches the accent that ACCENT sets, which also changes the sound, as it changes voltages in the circuits. Below 64 the drum only gets quieter; the original has no strokes that soft.
- **The hi-hats are one voice:** each stroke ends the one before, open or closed.
- **Cymbal choke:** squeezing a cymbal pad that sends aftertouch for its note stops the cymbal or the hi-hat.
- **C0 (24)** runs the pattern while you hold it, and **C#0 (25)** asks for a fill.

Each drum has two buttons on the panel: the left one is a plain stroke, the right one, with an orange line, an accented one.

## Shape the drums

| Drum | Knobs |
|---|---|
| Bass drum | TUNE: how long the pitch takes to fall, not where it ends. ATTACK: the click at its start. DECAY |
| Snare | TUNE: both of its tones. TONE: how long the noise lasts. SNAPPY: how loud the noise is |
| Toms | TUNE, DECAY |
| Rim shot, hand clap | LEVEL only |
| Hi-hats | CH DECAY for the closed one, OH DECAY for the open one; one LEVEL |
| Crash, ride | TUNE: how fast their memory is read, so a lower one is also longer |

## Write a pattern

![The pattern drawer open: a row of steps for each drum, with accents at the top and flams at the bottom](../../demo/drumr83-pattern.png)

1. Push a drum's button. The sixteen lamps along the front now show its steps.
2. Click a lamp to put a stroke there or take it out. It works while the pattern plays.
3. OPEN PATTERN shows all rows at once. Steps in the ACCENT row are louder, for every drum. In a step of the FLAM row, bass drum, snare, toms, rim shot and clap strike twice: a plain stroke, then the step's own.

| Control | What it does |
|---|---|
| START/STOP | runs the pattern; while the song plays, it goes by the song's tempo and position, otherwise by TEMPO |
| START BY | SONG: the pattern also runs whenever the song plays |
| SCALE | how long a step is: 1/8T is an eighth triplet, 1/16T a sixteenth triplet, 1/16 a sixteenth, 1/32 a thirty-second |
| LAST | how many steps a bar has: drag it, 1 to 16 |
| SHUFFLE | how late every second sixteenth comes: 1 is straight, 5 an exact triplet, and 7 puts it three quarters of the way to the next. Triplet scales stay straight |
| FLAM | the time between a flam's two strokes, about 16 ms at 1 to 48 ms at 8 |
| ACCENT | how much louder accented steps are |
| WRITE | the pattern you see and write: A, B or the fill |
| VARY | plays A, B, or both in turn, bar by bar |
| FILL EVERY | makes the last of every 16, 12, 8, 4 or 2 bars the fill |
| FILL | makes the next bar the fill |
| QUALITY | FINE calculates the circuits in steps half as long, for up to twice the processor time. A bounce always uses the finest |

CLEAR in the drawer empties the pattern you are writing and asks for a second push. Patterns are saved with the project and in patches. Loading a patch replaces all three and stops the pattern, but leaves START BY, OUTPUTS and QUALITY where they are.

In a script a row is text, a letter for each step: `scripts/synth set a_bd="x...x...x...x..." a_oh="..x...x...x...x."`. `a_` is A, `b_` B and `f_` the fill.

## Separate outputs

Drum-R83 has a stereo output for the mix and ten more, one for each drum; both hi-hats share one.
In Logic, add it as a multi-output instrument, then set OUTPUTS to APART. Each drum then leaves the mix and goes to its own output, after its LEVEL but before VOLUME and the effects.
It also has more low bass there: the original's mixer has a capacitor that takes away what is below about 130 Hz, and its separate outputs don't.

**With an ordinary stereo instrument, or in the app, APART is silent**: nothing is connected to the other outputs. This has been tried in our test host, not yet in Logic.

## Launchkey 61

Faders 1 to 8 are the levels of bass drum, snare, low, mid and hi tom, clap, hi-hat and crash. The knobs are the bass drum's TUNE, ATTACK and DECAY, the snare's TONE and SNAPPY, CH DECAY, OH DECAY and ACCENT. The ninth fader is VOLUME.
The sixteen pads play notes 36 to 51, a full kit. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).
The MK2's PLAY and STOP turn START/STOP on and off. Its loop button asks for a fill; REWIND and FAST FORWARD load the patch before and the next.

## What differs from the original

Against recordings of one TR-909, bass drum, snare, toms and hand clap are within about 1 dB in most octaves, and the rim shot within 2.3, though its low end is thinner. **The bass drum is some 9 % higher than the recorded one;** ours keeps the circuit's printed values.

- **Hi-hats and cymbals** are our own sounds, as above. You can't load recordings in their place: the sampler that Drum-R83 could share holds shorter sounds of another kind. Put a sampler beside it for that.
- **Accent** is one row for all drums. On the original, bass drum, snare, toms and closed hi-hat also have a normal and an accented stroke of their own on each step; here, play those from a keyboard or the host.
- **Flam** is one row too, where the original writes it for bass drum, snare and toms separately. Its eight times are from the manual of a software emulation, not measured on an original.
- **Shuffle** has seven settings at every scale. On the original, 1/32 has four: 1 and 2 are alike, and so are 3 and 4, and 5 and 6.
- **One pattern** with a variation and a fill, in place of the original's memories, songs and recording by tapping along.
- **Added:** START BY, FILL EVERY, flams on rim shot and clap, softer strokes, cymbal choke and the effects.
- **Left out:** tape, sync and trigger sockets, and sending the pattern out over MIDI.
- Pitch wheel and mod wheel do nothing.
- The patterns that come with it take 5 to 12 % of one core of an M5 Pro, and every drum eight times a second about 30 %.

How it works, with the measurements: [design](../../notes/drumr83.md). Where the numbers come from: [findings](../../notes/findings.md#drum-r83-based-on-the-roland-tr-909).
