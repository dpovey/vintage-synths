# Comp-Te62: how it is made

A leveling amplifier based on the Teletronix LA-2A: a glowing panel beside a light sensor turns the sound down. How to use it is in the [manual](../plugins/compte62/README.md).
The name: Te for Teletronix, 62 for the year of the first ones, [by Universal Audio's history](https://help.uaudio.com/hc/en-us/articles/215779663). The circuit is that of a later one: the drawing is of December 1965, in a manual of 1966, and has R37, the trimmer that EMPHASIS stands for.
Diagram: [comp-te62-flow.html](comp-te62-flow.html); select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| Teletronix, [manual of the LA-2A](https://tile.loc.gov/storage-services/master/mbrs/recording_preservation/manuals/Teletronix%20Model%20LA-2A%20Leveling%20Amplifier.pdf), 1966, with the drawing S-1014-1: "the drawing" | every part of the circuit, volts at rest, distortion, frequency response, how fast it is said to be |
| Universal Audio, [manual of the 2-LA-2](https://manualmachine.com/universalaudio/2la2/20051275-user-manual), 2008, a later unit with two channels | how fast its makers say that a T4 cell is |
| General Electric's data sheets ET-T3030, ET-T985 and ET-T1288A | the curves of the valves 12AX7A, 12BH7A and 6AQ5A |
| Norman Koren, [Improved vacuum tube models for SPICE simulations](https://www.normankoren.com/Audio/Tubemodspice_article.html) | the valves' equation |
| Simionato and Fasciani, [recordings of an LA-2A](https://www.kaggle.com/datasets/riccardosimionato/optical-dynamic-range-compressors-la-2a-cl-1b), CC BY-SA 4.0: "the recorded unit" | dry and compressed sound at 11 places of PEAK REDUCTION, in COMPRESS and LIMIT. The light cell is fitted to four of them |
| Steinmetz and Reiss, [examples from the test set of SignalTrain](https://csteinmetz1.github.io/tcn-audio-effects/), CC BY 4.0 | five pairs of 10 seconds, as MP3, recorded by others: a check only |

No published measurement of a T4 cell by itself was found, in papers or in the patent (US 3,258,707). So the cell is fitted to a whole unit's sound, by way of our model of the rest.

## The circuit

| Part | Values | Ours |
|---|---|---|
| Input | a transformer, 600 Ω to 60 kΩ | an exact 1:10, and nothing below 2 Hz: a sound's offset doesn't reach the valves' curve |
| Divider | 68 k, then the sensor to ground, with GAIN and PEAK REDUCTION, 100 k each, beside it; LIMIT puts 2.7 k between the side chain's tap and the sensor | a formula |
| Amplifier | both halves of a 12AX7A, then a 12BH7A as a follower of two halves; feedback over all, with the trimmer C4 | [its curve and its response](#the-amplifier), from the circuit in [`leveler_circuit.rs`](../crates/synth-dsp/src/fx/leveler_circuit.rs) |
| Output | a transformer, 15 kΩ to 600 Ω | an exact 5:1 into 600 Ω, with 300 H across the primary |
| Side chain | a 12AX7A with its halves in parallel, R37 for less bass, then a 6AQ5A, which drives the panel | solved part by part at each sample |
| T4 cell | a glowing panel, and a light sensor for the sound. A second sensor for the meter | [`glow.rs`](../crates/synth-dsp/src/glow.rs): [the cell](#the-cell) |
| Meter | OUTPUT +10, GAIN REDUCTION, OUTPUT +4 | the needle of the standard: 99 % after 0.3 s, 1.25 % too far. It reads the first cell |

[The circuit solver](circuit-solver.md) plays the side chain at the host's rate: nobody hears it, and only its light counts. The sound's own path runs at twice that. The loop round the light closes once in a sample, 21 µs at 48 kHz; the sensor takes milliseconds.

**The transformers** are taken as ideal but for the output's 300 H, a typical size, not a measured one. Their iron doesn't saturate. The recorded unit shows how much that leaves out: with a tone at 8 to 10 dB below digital full scale its third harmonic is 0.1 % of the tone at 30 Hz, 0.04 % at 50 and 0.01 % at 100 and above. We don't know how it behaves with more volts.

**The valves** are new in the solver, as `Circuit::triode` and `pentode` in [`valves.rs`](../crates/synth-dsp/src/solver/valves.rs). The equation is Koren's with one change: how softly a valve opens is a number of volts, not a share of the plate's. Our values are within 1 % of full scale of General Electric's curves for the 12AX7A, about 12 % for the 12BH7A and 5 % for the 6AQ5A. Koren's own 12AX7 puts the first stage's plate at 130 V; ours has 110, and the drawing 115.

### The amplifier

Four triodes under feedback, solved, take 22 % of a core for a chord, for a distortion of 0.07 %. So a test solves them once for a ramp and writes their curve down, and the plug-in plays that, between a lift of the treble by 0.2 dB at 15 kHz and what the capacitors and the output transformer do below 20 Hz. Against the solved circuit:

| Comes out at most at | What is left when one is taken from the other, many tones and noise | Second and third harmonic of 1 kHz, ours | The circuit |
|---|---|---|---|
| −12 dB of full scale | −52 dB | −62.8, −86.3 dB | −63.1, −85.1 |
| −6 | −50 | −57.3, −70.3 | −57.5, −70.3 |
| −2 | −46 | | |
| −1 | | −46.2, −41.8 | −57.3, −44.3 |
| +2, clipping | −16 | −38.5, −23.5 (at +1) | −26.4, −24.4 (at +1) |

From about 2 dB below full scale the valves' grids carry current, which moves their bias with the sound. The table doesn't know that, so ours clips a little differently there.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| Which is LIMIT? | the drawing has R7 in the circuit for LIMIT. Red handwriting on the scan says the opposite | R7 in the circuit for LIMIT | with it the side chain hears more than the amplifier gets, so the sound is held more firmly. The recorded unit does the same in the mode that its makers call LIMIT |
| How large is R7? | the drawing: 2.7 k. The recorded unit behaves as with about 1.2 k | 2.7 k | the drawing. From 10 dB down, our LIMIT turns down 1 to 4 dB more than that unit |
| How fast does it answer? | the manual of 1966 says 10 µs, that of the later 2-LA-2 about 10 ms | about 2 ms | the recorded unit falls by 8 dB within 3 ms |
| How long does it hold on? | half for 0.06 s, the rest for 0.5 to 5 s; the 2-LA-2's manual says 1 to 15 | half in under 0.1 s, 1 dB left after half a second | [the recorded unit](#the-cell) |
| C11, from the last valve to the panel | the drawing: 0.01 µF. The reissue: 0.1 | 0.01 | the drawing |
| Where stands C4? | a trimmer, 50 to 380 pF | 100 pF | flat within 0.2 dB from 20 Hz to 15 kHz; the manual asks for 0.1 |
| How much does it make up? | the manual of 1966: 40 ± 1 dB. The drawn parts: about 45, with ideal transformers | 45 | the drawing's parts. Real transformers lose something; how much isn't known. Only GAIN's mark for the same level moves |
| Which year is in the name? | Universal Audio's history: 1962. The drawing: December 1965 | 62 | a name has the instrument's year |

## The cell

The panel is an electroluminescent sheet, a capacitor that glows as its voltage swings. In ours the light grows with the power of 4.5 of the volts, and gets weaker below 240 Hz. The sensor is a photoresistor: light frees charges in it, which find each other within about 25 ms or fall into traps, and a trap gives its charge back within about 200 ms. So a short flash is forgotten at once, and after much light the last of it takes seconds.

**How it was fitted.** The recorded unit's gain was measured every millisecond. Its output, taken back through the amplifier's curve, gives the volts at the sensor, and our side chain, fed with those, gives the volts at the panel. So the cell could be fitted without its loop.

- **In the fit:** COMPRESS with PEAK REDUCTION at 4, 6, 8 and 10, from the set's training file. Free were the light's power, its corner and the steady part, five numbers of the sensor, and the level at each of the four places. The panel's capacitance was tried at 0.2, 1, 2 and 4 nF; 1 nF is best.
- **Kept out:** the places 3, 5, 7 and 9, all of LIMIT, the set's test file, and SignalTrain.

**What came of it,** with the whole loop closed, compared in blocks of 10 ms with a steady difference in level taken out. The first table is the set's test file, one minute, with our knob at the same mark as theirs:

| dB rms from the recorded gain, PEAK REDUCTION at | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|
| COMPRESS | 0.51 | 0.59 | 0.55 | 0.49 | 0.47 | 0.48 | 0.75 | 0.92 |
| LIMIT, with R7 as drawn | 0.54 | 0.57 | 0.55 | 0.46 | 0.52 | 0.79 | 1.19 | 1.79 |
| LIMIT, with 1.2 k | 0.55 | 0.60 | 0.61 | 0.48 | 0.51 | 0.57 | 0.93 | 1.25 |
| COMPRESS, if ours didn't level at all | 0.76 | 1.44 | 2.14 | 2.79 | 3.59 | 4.30 | 5.35 | 5.93 |

| SignalTrain's five, our knob where it fits best | Mode | Our mark | dB rms from the recorded gain | Without any leveling |
|---|---|---|---|---|
| electric guitar, PEAK REDUCTION 65 of 100 | COMPRESS | 0.42 | 0.92 | 1.38 |
| piano, 65 | COMPRESS | 0.42 | 0.42 | 1.86 |
| song, 80 | LIMIT | 0.50 | 0.48 | 1.91 |
| another piano, 80 | LIMIT | 0.54 | 0.35 | 2.69 |
| acoustic guitar, 65 | LIMIT | 0.38 | 0.27 | 0.53 |

What is left of SignalTrain's sound after ours is taken away is 22 to 28 dB below it. For the test file above it is 9 to 14 dB; we haven't found out what makes the difference. `scripts/leveler_match.py DRY COMPRESSED --reduction fit --volts 2.49` does the same for any pair of files.

**Where it is off:** at PEAK REDUCTION 9 and 10 loud bass is turned down up to 6 dB too much. At low settings it does too little: at 3 the gain moves by 1.0 dB and the recorded one by 2.2, at 4 by 2.9 and 4.3, at 5 by 5.4 and 6.4. From 6 on they are within 0.6 dB in COMPRESS.

Something in the recorded unit may run out at the top: where it turns down most, a tenth of the test file, its LIMIT adds only 0.4 to 2 dB to COMPRESS from 6 up. We tried three causes on the open loop, each fitted anew to the same four places:

| Tried | The fit's cost | COMPRESS 10 | LIMIT 9 | LIMIT 10 |
|---|---|---|---|---|
| ours | 19 800 | 1.48 | 2.88 | 5.38 |
| no light from volts that stand still | 22 100 | 1.51 | 3.26 | 6.03 |
| a sensor that lets no more through than a limit | 19 600 | 1.46 | 2.84 | 5.20 |
| a panel that glows no brighter than a limit | 17 100 | 1.31 | 2.59 | 4.68 |

The numbers are dB rms on the test file; an open loop shows a larger error than the closed one. The first makes it worse. A panel with a limit helps a little and explains a small part, so ours has none.

**It forgets sooner than the manual says.** After five seconds that were turned down by 18 dB, half of the decibels are back after 45 ms, 1 dB is left after 0.7 s and 0.3 dB after 1.4 s; after a hundredth of a second it is 15 ms, 0.4 s and 1.1 s. The recorded unit is as quick. After two seconds ours remembers nothing. A real cell is said to remember for minutes; the recordings are too short to show that.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Digital full scale is how loud? | a sine's peak of 13.8 V, so that +4 dBu is at −18 dB | how studios often set their converters. The recorded unit's converters gave about 2.5 V, so with the knobs at the same marks ours works harder |
| The pots | both rise by about the same number of decibels for each mark, with 7 % left in the middle | the recorded unit's PEAK REDUCTION does, within 1 dB from 4 to 10. For GAIN it is an assumption: the drawing has the same 100 k |
| The amplifier: solved, or a table? | a table with two filters | the whole plug-in then takes 5 to 6 % of a core for a chord, and below clipping [nothing is lost](#the-amplifier) |
| Mono or stereo? | two units; LINK joins them, as a terminal on the original's back does. On at first | otherwise a loud sound at one side pulls the picture to the other |
| Emphasis | on the panel | on the original it is a screwdriver's trimmer on the back |
| Hum and hiss | none | nobody asks for them |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

## What was checked

By the tests in `crates/synth-dsp/src/fx/leveler_tests.rs`, `glow.rs` and `vu.rs`, `scripts/leveler_circuit.py` and the check `compte62` in `scripts/check.sh`:

- **ngspice,** a simulator that shares no code with ours, with a netlist typed from the drawing: gains of both circuits within 0.03 dB from 20 Hz to 15 kHz, and eleven tones, far into clipping, within 0.3 % in level and 0.5 dB in every harmonic louder than −80 dB.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places, but for the pots, which ours leaves out of the circuits, and 1 kΩ that it has before the side chain's first grid.
- **The meter:** each of its three positions, within 0.1 dB of the level that comes out or of what is turned down.
- **An offset** of full scale in the input changes the level by less than 0.1 dB, and 20 Hz comes out as loud as 1 kHz within 0.2.
- **The manual's figures.** Distortion is 0.07 % at +9 dBm and 0.14 % at +15; the manual allows 0.35 % at +10 and 0.75 % at +16. Volts at rest are within 5 % of the drawing's at the plates, and within 0.1 V at the cathodes of the 12AX7A.
- **Folding,** at 48 kHz: with the sound coming out 3 dB or more below full scale, what folds back is at least 55 dB below a tone. At −1 dB and above, where it clips, a tone of 15 kHz folds back 35 to 52 dB below itself, one of 9 kHz 79.
- **Knobs** make no sound of their own above 80 dB below full scale, and a host's steps of 512 samples add little to what a smooth hand does.
- **Rates** from 44.1 to 192 kHz: as loud, and as much turned down, within 0.1 dB up to 1 kHz. High tones are turned down less by a slow host, whose few steps blunt the side chain: 0.4 dB at 10 kHz with little to turn down, and with a loud one of 12 kHz and PEAK REDUCTION at 70, 22.9 dB at 44.1 kHz against 24.8 at 96.
- **What could throw it off:** noise ten times over full scale, the most that it lets in, with the knobs jumping, and input that is no number. Every sample was solved, and it came back to rest.
- **Cost:** 5 to 6 % of one core of an M5 Pro for a chord in stereo, up to 10 % for white noise at full scale, 3 % while its tail lasts, and nothing at rest. Measured while the Mac did much other work.

**Not done:** nobody has heard it, set it beside a real one, or tried it in Logic. All of SignalTrain, 20 hours in one archive, was not fetched.
