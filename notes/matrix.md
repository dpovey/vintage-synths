# Grid-E71's pin matrix

For whoever changes the matrix. [Interactive diagram](matrix-flow.html): each part in Grid-E71 beside what a Synthi 100 was expected to need, before Desk-E71 was built
(download it and open it in a browser). How to play Grid-E71 is in [its manual](../plugins/gride71/README.md).

## Decision

Build the synth of the Synthi A's size first, with a matrix that any size can use. Grid-E71 is that stage, and [Desk-E71](deske71.md) the second.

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
- **Rows are in volts,** those of EMS's handbook or [of its circuits](gride71.md), and each column reads them at its own scale: 0.32 V an octave for oscillators 1 and 2, 0.26 for oscillator 3, 0.2 for the filter. For the channels each volt [adds as much loudness](gride71.md#the-output-channels-part-by-part) as the one before.
- **A pin fades in and out** within 30 ms, so it can be moved while the synth sounds.
- **The matrix costs the same with any pins:** every column always adds up all 16 rows ([F-233](findings.md#grid-e71-based-on-the-ems-synthi-a)).

## Loops

Any output can feed any input, so a loop has to be computable, bounded and in tune.

**Computable: the modules run in one fixed order, twice for each sample of the host.** Envelope, oscillator 3, oscillator 1, oscillator 2, noise, filter, ring modulator, envelope signal,
springs, channels. A column whose source runs later in that order reads its value from the step before.

**What that step costs.** It is 10.4 µs at 48 kHz, which turns the phase by 3.75° for each kHz. So before each step of the filter, what comes back to it through the envelope shaper or the ring modulator is worked out from where their sounds are about to be, on a straight line through the last two steps; afterwards both are worked out from where the filter's sound is. A ring modulator that
doesn't hear the filter goes before it and needs no guess. Measured on a tone through the filter, fed back through the ring modulator with a second tone at B, against the same patch at eight times the rate, for the parts one and two times B's frequency away:

| Filter and tone at | With the guess | A step late |
|---|---|---|
| 262 Hz | within 0.1 dB, 0.33 dB at the faintest | 0.1 dB, 1.7 dB |
| 561 Hz | 0.02 dB, 0.06 dB | 0.2 dB, 2.1 dB |
| 1,202 Hz | 0.1 dB, 0.2 dB | 0.9 dB, 3.5 dB |

Loops from CHANNEL 1 or 2 or the springs back to the filter, from the filter through the envelope shaper and then the ring modulator back to it, into any frequency, and of the oscillators into each other, still have the late step. The loop that matters most, the filter's own resonance, is solved without any delay.

**Bounded: every row stops at 5 V,** softly for the springs; the channels' at −9.4 and +9 V; the filter's and the ring modulator's stop where [their](gride71.md#the-filter-part-by-part) [amplifiers](gride71.md#the-ring-modulator-part-by-part) do, at −5.9 and +7.4 V and at about −5 and +6.6 V with tones; the oscillators' waves reach −5.4 and +3 V; the keyboard's pitch, the row the sequencer shares with the stick, and the sum in a column stop at 15 V. A value that isn't a finite number becomes 0. All 256 pins
at once drive the rows to their limits and hold them there. The channels and the output pass no direct current, so that is silence after a thump, until pins come out.

| Other way | Why not |
|---|---|
| Solve all modules together at each step | exact, but a 16 x 16 system of equations with saturating parts, solved 96,000 times a second |
| Sort the modules for each patch | a loop still needs one late step somewhere, and the sound would change when a pin moves the order |
| A higher rate | halves the error for twice the load; possible later without changing patches |

## Sound without a key

Most drones need no key: a pin from an oscillator to a channel is enough. Nothing sounds until a key, ATTACK or PLAY is touched, and loading a patch or project puts the synth back to that unless a key is
held. A host sets switches while it loads, so for half a second after a load a switch that moves doesn't count as a touch.

## The Synthi 100

Stage 2 is [Desk-E71](deske71.md): the same board, pins, volts and loops, with two matrices, all modules and the 256-event sequencer.

**Patches stay valid** by three rules. Desk-E71 is a synth of its own, so Grid-E71's parameters and jacks don't change. Shared blocks keep their sound, checked with `scripts/same_sound.py`. Jacks are saved by name and new ones go
at the end of a board's rows or columns.

## In Frankensynth-26

Two parts fit its slots: the oscillators' shapes and the filter ([modular.md](modular.md#slots-and-their-parts)). Two don't. The trapezoid has no sustain level or release, and starts itself again, which Frankensynth-26's envelope
controls can't say. The springs need a MIX and a slot of their own; the chorus slot has neither, and the shared effects already have a reverb.
