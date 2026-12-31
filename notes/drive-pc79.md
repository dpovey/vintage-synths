# Drive-Pc79: how it is made

An effect plug-in based on the ProCo Rat: a chip that amplifies far more than it can deliver, two diodes that clip the rest, and a filter. How to use it is in the [manual](../plugins/drivepc79/README.md).
The name: Pc for ProCo, 79 for the year that it was [first in ProCo's catalogue](https://jhspedals.info/blogs/news/proco-rat-pedal-myths-history-and-timeline). Diagram: [drive-pc79-flow.html](drive-pc79-flow.html); select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| General Guitar Gadgets' [redraw](https://generalguitargadgets.com/pdf/ggg_rodent_sc.pdf): "the redraw" | every part's value |
| Tonepad's [La Rata](https://www.ultimate-guitar.com/static/storage/forum/attachment/a/f/94034__tonepad_rat-1.pdf), which calls itself the original circuit | the same values, typed by someone else |
| Madbean's [Runt](https://www.madbeanpedals.com/projects/_folders/1590A/pdf/Runt2020.pdf), a clone with a parts list | the same values again, and volts measured on a finished one |
| National's data sheet of the LM308, December 1994, in [McGraw-Hill's copy](https://highered.mheducation.com/sites/dl/free/0073373796/443736/LM308.pdf) | a drawing of its 29 transistors, and curves of its gain, its speed and how far its output goes |
| [EGFxSet](https://egfxset.github.io/) (Pedroza and others, 2022, CC BY 4.0) | guitar notes, dry and through a real RAT2 made in 2010, with DISTORTION and VOLUME all the way up and FILTER at half |

We couldn't open an [AES paper](https://www.aes.org/e-lib/browse.cfm?elib=21727) of 2022 about what the LM308's speed does to this pedal.

## The circuit

The whole sound path is solved part by part: [`rat_circuit.rs`](../crates/synth-dsp/src/fx/rat_circuit.rs), by [the circuit solver](circuit-solver.md), at eight times a host's 48 kHz.

| Part | Values | Ours |
|---|---|---|
| Input | 22 nF, 1 M to half the supply, 1 k and 1 nF | the circuit |
| Amplifier | an LM308 with a 100 k pot from its output to its input, 100 pF beside it | [a simpler model](#the-chip) of the chip; the rest is the circuit |
| What sets how much it amplifies | the pot over 560 Ω with 4.7 µF, and over 47 Ω with 2.2 µF: together they ask for 2300 times. The capacitors make that less below 60 Hz and 1.5 kHz | the circuit |
| Clipper | 1 k, 4.7 µF, and two 1N914 diodes to ground, one each way | the circuit |
| Filter | a 100 k pot, 1.5 k and 3.3 nF: from 32 kHz down to 475 Hz | the circuit |
| Follower | a 2N5458 with 10 k, so that what comes after doesn't change the filter | the circuit |
| VOLUME | a 100 k pot | a factor, by the same curve |

All three pots are audio types: 15 % at the middle. FILTER's 15 k at the middle is borne out by the recordings, which fit worse with 8 k or 30 k there: 2.3 to 3.0 dB and 2.5 to 3.2 off, against 1.2 to 2.1 (all with the later chip's speed).

**What makes it sound as it does:** at full DISTORTION the resistors ask for 67 dB, but the capacitors hold the bass back, and above 170 Hz the chip can't follow. So it amplifies most near 500 Hz, about 1300 times, and less and less above that, which clips the treble less than the middle. The diodes then hold everything within about 0.65 V.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| Where does the follower's gate rest? | the redraw: at 2.8 V, from two resistors. La Rata and the Runt: at 0 V | 0 V | two against one. It changes the level by 0.4 dB, and the harmonics by a tenth |
| How is half the supply made? | with two of 100 k in La Rata and the Runt, and two of 10 k in the redraw | 4.5 V, without a source resistance | it feeds only 1 M |
| Volts at rest | the Runt's builder, at 9.42 V and with another chip: 4.66 V at the output, 1.61 V at the follower | 4.5 and 1.60 V, at 9 V | the transistor's values are chosen within its data sheet's range to give this |

### The chip

[`rat_circuit.py`](../scripts/rat_circuit.py) has the LM308 with all its 29 transistors, from the data sheet's drawing, in ngspice. They are ordinary models, since the sheet gives no values for them, so the first question is how near that comes:

| At ±15 V | Data sheet | All transistors, as we use them | With R19 as drawn |
|---|---|---|---|
| Gain at 10 Hz, 100, 1 k, 10 k and 100 k | 92, 73, 52, 33, 15 dB | 92, 72, 52, 32, 13 dB | 89, 69, 49, 29, 10 dB |
| Speed, falling and rising | 0.29 and 0.20 V/µs | 0.18 and 0.14 V/µs | 0.12 and 0.10 V/µs |
| How far from the supply its output stops, with 0 to 5 mA | 0.4 to 2.3 V | up 0.6 to 1.3 V, down 0.7 to 2.5 V | |

**Three things in it are ours, not the drawing's.** R19, which sets the current for the first stage, is 3 k and not 6.4 k: with our transistors the drawn one gives too little gain and speed, and 3 k comes nearer to the sheet. And two of the output's transistors are 4 and 3 times as large as the rest, because the output otherwise stopped much further from the supply than the sheet says. The sheet gives no sizes.
The drawn R19 doesn't change what follows: up to 0.5 V our simpler chip is then 0.4 dB off in even and odd harmonics, and with the loud high tone 6.0 and 2.9.

Solving 29 transistors twice, eight times a sample, would cost too much for what it adds. So ours has what matters of them: a pair that charges 30 pF, 400 kHz of gain-bandwidth (the sheet's curve less a tenth, for the lower supply), different speeds up and down, different stops above and below, an output that gives at most 5.6 mA, and the two transistors that keep its inputs within half a volt.

The harmonics of clipped tones, against the version with all transistors, in dB rms over harmonics 2 to 7:

| | Even, tones up to 0.5 V | Odd | Even, 2.5 kHz at 1 V | Odd |
|---|---|---|---|---|
| **ours** | 0.9 | 0.4 | 5.0 | 1.5 |
| a chip nearly a third slower | 0.9 | 0.4 | 5.5 | 1.0 |
| 5 times as fast, and alike up and down | 1.2 | 0.5 | 32 | 2.2 |
| a TL071's speed and gain-bandwidth, alike up and down | 0.8 | 0.4 | 32 | 2.3 |

**So for notes up to half a volt, the chip's famous slowness decides little in our model.** What people hear as the LM308 is said to be its slew rate. Such notes keep their harmonics within 1.4 dB even with a chip 70 times as fast. Two things do matter:

- **Its gain-bandwidth,** for sounds soft enough not to clip: it says how much treble is amplified at all.
- **That it is not alike in both directions.** Its output stops 1.3 V above ground but 0.65 V below the supply, and so a clipped note has even harmonics, about 18 dB below the first. For very loud high tones, where its output is nothing but ramps, the different speeds up and down take that part over. Ours has those even harmonics 5 dB too soft.

This is about a model, held against transistors that we chose ourselves. We have not measured an LM308.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Which Rat? | the LM308 of the first ones, with the FILTER knob of 1981 | it is the pedal that people look for. With the later chip's speed ours is 0.1 to 1.2 dB nearer the recordings below, which are of a later one |
| Mono or stereo? | two circuits with the same knobs | a wide sound stays wide |
| How fine are the steps? | 8 a sample at 44.1 and 48 kHz, 4 at 88.2 and 96, 2 above | with FILTER at half and 2 steps, tones that aren't in the sound came out as loud as 31 dB below it, with 4 steps 50, with 8 62 |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions): what a loud pickup gives at its peaks |
| Where does VOLUME start? | 70 % | pink noise at −18 dB then comes out 0.6 dB louder with DISTORTION at half |
| A lamp | shows ON | the first ones had none; ours needs to show its state |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

## What was checked

By the tests in `crates/synth-dsp/src/fx/rat_tests.rs`, `scripts/rat_circuit.py` and the checks in `plugins/drivepc79/checks.sh`:

- **ngspice,** a simulator that shares no code with ours, given the same simpler chip: soft sounds within 0.05 dB from 30 Hz to 8 kHz at three settings of DISTORTION, and sixteen tones from 3 mV to 1 V within 0.3 % in level and 0.5 dB in every harmonic louder than −60 dB. `scripts/fxmatch.py curve rat full` and `drive rat full` repeat it at a coarser step.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places, but for 1 GΩ to ground that the solver needs at the diodes.
- **Folding,** at 48 kHz with DISTORTION up and the filter open: at worst 60 dB below the tone, for 5 kHz at full scale; 85 or more below it for tones of 440 Hz and 1.1 kHz.
- **Knobs** make no sound by themselves (106 dB below full scale), and don't click when a host moves them in steps of 512 samples.
- **Rates** from 44.1 to 192 kHz: as loud within 0.1 dB.
- **What could throw it off:** noise ten times over full scale, the most that it lets in, with the knobs jumping, and input that is no number. Every sample was solved, and it came back to rest.
- **Tail:** 3 s, by when it is 98 dB below full scale. After that, the clipper's 4.7 µF still keep some charge for about 20 s, as they would in the original. The next note is then up to 0.1 dB louder for its first moment.
- **Cost:** in stereo on an M5 Pro, 14 to 18 % of one core for a chord, 12 to 13 for a guitar note, up to 38 for loud white noise. It was measured while the Mac did other work.

## Against recordings of a real one

Five notes of [EGFxSet](https://egfxset.github.io/), each played once and recorded dry and through a RAT2. `scripts/fxmatch.py pair` plays the dry note through ours and compares pitch by pitch and moment by moment. The set's files were made equally loud, so nobody knows how many volts went in; 2 V at the peaks fits best of 1, 2, 4 and 8, and is used for all five. (Only for Bridge 2-10 is 4 V a tenth of a dB closer, with the LM308.)
That pedal is from 2010 and has a later chip, so ours was also tried with one half as fast again, 600 kHz:

| Note | Dry | Ours, an LM308 | With the later chip's speed |
|---|---|---|---|
| Bridge 6-3 | 15.1 dB off | 1.6 | 1.4 |
| Neck 5-2 | 16.7 | 1.4 | 1.3 |
| Bridge 6-0 | 16.2 | 2.0 | 1.9 |
| Bridge 2-10 | 13.0 | 2.4 | 1.2 |
| Bridge-Middle 4-5 | 18.4 | 2.2 | 2.1 |

With the later chip's speed every octave from 63 Hz to 16 kHz is within 0.7 dB over the whole note. In the loudest third the lowest octave is up to 7.5 dB too loud in ours, for the one note that has next to nothing there.
FILTER at half and DISTORTION at full fit as they are: 8 k or 30 k at the filter, or 30 k at DISTORTION, are all further off.

**What this doesn't show:** other settings, and how loud the pedal is. Nobody has heard ours against a real one or tried it in Logic, and no original with an LM308 was compared.
