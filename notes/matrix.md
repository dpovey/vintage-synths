# Grid-71's pin matrix, and the way to a Synthi 100

For whoever changes the matrix or builds the larger synth. [Interactive diagram](matrix-flow.html): each part in Grid-71 today beside what a Synthi 100 needs
(download it and open it in a browser). How to play Grid-71 is in [its manual](../plugins/grid71/README.md).

## Decision

Build the synth of the Synthi A's size first, with a matrix that any size can use. Grid-71 is that stage. The full Synthi 100 is stage 2, not started; its size is XL.

| Option | For | Against | Verdict |
|---|---|---|---|
| **Small synth first, shared matrix** | proves loops, pins and saving on 256 holes; a playable synth in its own right | the large one still needs its own panel | chosen |
| Synthi 100 at once | no second panel | 7,200 holes and its least documented circuits before anything plays | rejected |
| A parameter for each hole | hosts could automate pins | 256 more parameters, which is all `synth-surface` holds; 7,200 later | rejected |

## Pins

- **A pin is one byte** in a board of 16 rows by 16 columns, shared by the panel, the project and the engine ([how it is saved](cables.md#a-matrix-instead-of-jacks)). In files it is
  `"noise > filter_in green"`.
- **Its colour is its strength:** white 1 ± 5 %, fixed for each hole; red exactly 1; green 0.19 ± 5 %.
- **A column adds up its pins.** The original's columns are weighted averages: with no buffer behind it, each pin loads the others. Averaging would make every level depend on every
  other pin in the column. We took what the known buffering modification gives, a true sum.
- **Rows are in volts,** those of EMS's handbook, and each column reads them at its own scale: 0.32 V an octave for oscillators 1 and 2, 0.26 for oscillator 3, 0.2 for the filter, 15 dB a volt for the channels.
- **A pin fades in and out** within 30 ms, so it can be moved while the synth sounds.
- **The cost doesn't depend on the pins:** every column always adds up all 16 rows ([F-233](findings.md#grid-71-based-on-the-ems-synthi-a)).

## Loops

Any output can feed any input, so a loop has to be computable, bounded and in tune.

**Computable: the modules run in one fixed order, twice for each sample of the host.** Envelope, oscillator 3, oscillator 1, oscillator 2, noise, filter, ring modulator, envelope signal,
springs, channels. A column whose source runs later in that order reads its value from the step before.

**What that step costs.** It is 10.4 µs at 48 kHz, which turns the phase by 3.75° for each kHz. A loop through the filter and back therefore rings
a little off. Measured on the filter fed back through the ring modulator, against the same loop at eight times the rate:

| Rings at | Exact | Error in the loop | Error of the filter alone |
|---|---|---|---|
| 537 Hz | 534 Hz | 11 cents | 8 cents |
| 1,159 Hz | 1,145 Hz | 22 cents | 15 cents |
| 2,514 Hz | 2,460 Hz | 38 cents | 30 cents |

So the late step itself costs 8 cents at most there. The loop that matters most, the filter's own resonance, is solved without any delay.

**Bounded: every row stops at 5 V,** softly for the filter, ring modulator, springs and channels; the keyboard's pitch, the row the sequencer shares with the stick, and the sum in a column stop at 15 V. A value that isn't a finite number becomes 0. All 256 pins
at once drive the channels to their limit and hold them there. The output has no direct current, so that is silence after a thump, until pins come out.

| Other way | Why not |
|---|---|
| Solve all modules together at each step | exact, but a 16 x 16 system of equations with saturating parts, solved 96,000 times a second |
| Sort the modules for each patch | a loop still needs one late step somewhere, and the sound would change when a pin moves the order |
| A higher rate | halves the error for twice the load; possible later without changing patches |

## Sound without a key

Most drones need no key: a pin from an oscillator to a channel is enough. Nothing sounds until a key, ATTACK or PLAY is touched, and loading a patch or project puts the synth back to that unless a key is
held. A host sets switches while it loads, so for half a second after a load a switch that moves doesn't count as a touch.

## What stage 2 would add

The Synthi 100 has two 60 x 60 matrices, one for sound and one for control, and between them 12 oscillators, 2 noises, 4 low-pass and 4 high-pass filters, 3 ring modulators, 3 trapezoid
envelopes, 2 reverbs, an octave filter bank, a slew limiter, an envelope follower and a pitch-to-voltage converter, with a 256-event sequencer
([EMS's product list](https://emssynthesisers.co.uk/emsprods.html)).

| Part | From Grid-71 | New |
|---|---|---|
| Matrices | the board takes any number of rows and columns; pins, colours, saving and scripts | a second board; a panel that shows 7,200 holes, with a lens or a view of one part; pins of one strength (10 k) |
| Engine | the fixed order and the limits | adding up only the pins that are in, or 7,200 sums a step cost about 28 times Grid-71's; several modules of a kind |
| Oscillators, filters, envelopes, ring modulators, springs | the blocks in `synth-dsp` | the ranges of the 100's own modules, its high-pass filter, slew limiter and envelope follower |
| Sequencer | the recorder, which plays one key at a time | three layers of two voltages and a key, a fourth of keys only, editing, playing backwards, an external clock |
| Octave filter bank | the band filters of `synth-dsp` | the bank |

**Patches stay valid** if stage 2 follows three rules. It is a synth of its own, so Grid-71's parameters and jacks don't change. Shared blocks keep their sound, checked with `scripts/same_sound.py`. Jacks are saved by name and new ones go
at the end of a board's rows or columns.

**Open before it starts:** whether its schematics scan is complete (listed, not checked), and whether anyone wants to play 7,200 holes on a screen. Trying Grid-71 first answers the second.

## In Graft-26

Two parts fit its slots: the oscillators' shapes and the filter ([modular.md](modular.md#slots-and-their-parts)). Two don't. The trapezoid has no sustain level or release, and starts itself again, which Graft-26's envelope
controls can't say. The springs need a MIX and a slot of their own; the chorus slot has neither, and the shared effects already have a reverb.
