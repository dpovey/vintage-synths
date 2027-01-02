# Flange-An79: how it is made

An effect plug-in based on the A/DA Flanger: a delay chip whose clock goes from 35 kHz to 1.29 MHz in one sweep. How to use it is in the [manual](../plugins/flangean79/README.md).
Diagram: [flange-an79-flow.html](flange-an79-flow.html); select a box for what the original does and what ours does.

The name: An for Analog/Digital Associates, 79 for the date on the drawing that it follows, 13 October 1979. The pedal itself was first sold in 1977.

## Sources

| Source | Gives |
|---|---|
| The maker's drawings of revisions 3 and 4, in the archive at [moosapotamus.net](https://moosapotamus.net/2012/01/a-da-flanger-sad1024/) | every part's name and what it is joined to, and the kinds of chips. No values |
| The maker's calibration sheet, in the same archive | the clock's two ends, where the triangle's top belongs, and that ENHANCE all the way up stays just short of singing |
| The owner's manual, in the same archive | 14 to 0.4 ms, 0.04 to 10 turns a second, 20 Hz to 16 kHz, a gain of ±1.6 dB, 0.5 MΩ in, 2 kΩ out; a curve of its notches at 1 ms; the front with its settings |
| A list of parts in the same archive, read off one real board of revision 3 that had been changed | values |
| [Charlie Barth's list](https://moosapotamus.net/wp-content/uploads/2023/11/ADAflangerBOM.pdf) for his copy | values |
| Panasonic's data sheet of the [MN3010](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3010.pdf) | the delay chip |
| The data sheets of the RC3403, LM324, MC1458, CD4007, CD4047 and 2N4393 | the op-amps' speed and ends, the clock, the transistor that quiets the sound |

## Which version

Ours is **revision 3**, the maker's drawing 1081 of 13 October 1979 as revised in July 1980. The list from a real board is of that revision; nothing of the kind was found for revision 4. Both revisions have the MN3010.
The first units, of 1977 and 1978, had an SAD1024A, by [Premier Guitar](https://www.premierguitar.com/stompbox-classics-a-da-flanger); no maker's drawing of those was found.

### Where the two lists differ

The drawing has no values, and the two lists contradict each other. The maker's own figures decide: the manual has a frequency response of 20 Hz to 16 kHz, and a gain of ±1.6 dB.

| Hz | 30 | 100 | 300 | 1 k | 3 k | 8 k | 16 k |
|---|---|---|---|---|---|---|---|
| Barth's values, dB | -3.4 | -2.3 | -2.9 | -5.3 | -5.0 | -2.8 | -2.6 |
| the board's values, dB | -44.9 | -34.5 | -25.7 | -18.6 | -14.8 | -13.9 | -14.4 |

The manual has the two on separate lines, and doesn't say what ±1.6 dB is measured from. It can be read in two ways:

- **How even the sound is.** With Barth's values the clean sound stays within ±1.5 dB of its middle, which fits.
- **How loud it comes out.** Then neither list fits: with Barth's the clean sound is 2.3 to 5.3 dB quieter than what goes in, and with the board's 14 to 45 dB.

Barth's are far closer either way.

| Part | Ours, as Barth's | The board's |
|---|---|---|
| C1, R3 | 10 nF, 2.7 k | 100 nF, 4.7 k |
| R10, C7 | 27 k, 470 nF | 47 k, 4.7 nF |
| R32, R33 | 22 k; no figure of the maker's decides. They only set how quickly THRESHOLD opens and lets go | 2.2 k |
| R39, R40, C18 | 22 k, 68 k, 1.5 nF | 30 k, 47 k, 1.2 nF |
| R43 | 27 k | 4.7 k |
| C28, C4 | 100 nF, 22 µF | 4.7 nF, 68 µF |
| R47, R61 | 2.7 k each | R47 not fitted |

Round the delay chip the board's values are used, as Barth's copy has another chip there: R15 to R25, C13, C29 and R69.

**So the values are a builder's for most of the sound path,** and not read off an untouched original. What would settle them is a look at one, with a meter.

### Where the trimmers stand

| Trimmer | Ours | Why |
|---|---|---|
| T1, the chip's bias | 0.226, 7.74 V below the supply | the best bias by the chip's data sheet |
| T2, the most that ENHANCE gives | 0.244 | what comes round is then at most 0.97 of what went, at 1.1 kHz: just short of singing, as the calibration sheet asks |
| T3, the triangle | 0.118 | its top is where MANUAL's is, 12.30 V, as the calibration sheet asks |
| T4, T5, the clock's two ends | 0.378, 0.203 | 34.8 kHz and 1.3 MHz, as the calibration sheet asks |

## The circuit

The [solver](circuit-solver.md) plays two circuits from their parts, both in [`circuits/flangean79`](../circuits/flangean79): the whole sound path and the threshold. The sound path runs at 353 or 384 kHz from a host at any of the usual rates up to 192 kHz: eight times the rate at 44.1 and 48 kHz. The sweep is formulas, and the clock a table from ngspice.

| Part | Values | Ours |
|---|---|---|
| Input (IC1A) | twice as loud below and 13 times above 6 kHz | the circuit. This op-amp and the next come to their ends and go no faster than their data sheet says, 0.6 V a microsecond |
| Four diodes | hold loud sounds behind 20 k | the circuit. Two in a row are one diode of twice the volts |
| Sum (IC1B) | the sound, and what comes round through ENHANCE | the circuit |
| Delay chip (IC8) | two rows of 512 stages in turns | [a model of it](#the-delay-chip) |
| After it (IC2C, IC1C) | takes the clock out; turns the sound over or not, by the EVEN/ODD switch | the circuit. The switch takes 10 ms to go over, where a real one clicks |
| Quieting (Q1) | a transistor that shorts the delayed sound | the ohms that the volts at its gate give it |
| Way round (IC1D) | 22 k, 68 k, 1.5 nF and 510 pF take the treble out, then T2 and ENHANCE | the circuit |
| Mixer (IC2B) | dry and delayed by 68 k each, with the treble taken back down | the circuit |
| THRESHOLD (IC3A, IC3B) | makes the sound up to 13,000 times as loud, turns it over, and lets the lower of both through two diodes onto a capacitor: 48 ms to open, 97 ms to let go | the circuit |
| Supply | 15 V and half of it | steady |

Two of the chip's four outputs have sound at any moment and the other two rest. So half the resistors behind them see it.

**Even and odd.** At EVEN the delayed sound comes back the right way up: peaks at 0, 1, 2 times one over the delay. At ODD it comes back upside down, and the peaks are halfway between. What goes round is turned over too.

**ENHANCE.** All the way up a sound takes 2.1 s to fall by 60 dB at the longest delay, and 0.4 s at the shortest. It never sings by itself.

**THRESHOLD.** What falls below it loses the delayed sound, by 33 dB at EVEN and 42.5 at ODD; the clean sound stays. All the way down, a tone of 200 Hz at -20 dB of full scale opens it and one at -50 dB doesn't. All the way up, one at -50 dB does and one at -94 dB doesn't.

### The sweep

| | The maker's figures | Ours |
|---|---|---|
| Clock, MANUAL from end to end | 34.8 kHz to 1.3 MHz | 34.8 kHz to 1.29 MHz |
| Delay | 14 to 0.4 ms | 14.7 to 0.40 ms |
| RANGE all the way up, slow | the whole way | 35.2 kHz to 1.28 MHz, 36 times |
| The same at 10 turns a second | | 28 times |
| SPEED | 0.04 to 10 Hz | 0.041 to 10 Hz |

**The clock's law** makes the pedal what it is. The clock is a CD4047 that charges 51 pF through a transistor of a CD4007, and the sweep's volts are at that transistor's gate. The delay then goes nearly in a straight line with them: at every eighth of MANUAL's way it is 14.7, 13.1, 11.5, 9.7, 7.9, 5.9, 3.8, 1.5 and 0.40 ms. In pitch that is slow at the bottom and a rush at the top.
Transistors of a CD4007 differ widely. With others in ngspice, and T4 and T5 set anew, the delay stays within about 10 % over most of the way; near the fast end it differs more, 1.0 to 1.9 ms where ours has 1.5.

### The delay chip

`Chip::MN3010` of [the delay chip's block](bucket-brigade.md). Both rows get the same sound, each on the other half of the clock. So the clock of both together, from 35 kHz to 1.29 MHz, takes the samples, and the delay is 512 of its periods.

**Above 200 kHz its treble and its loss are assumed.** The data sheet allows a row 100 kHz, and its curves end at 200. The pedal runs a row at up to 645.

| A row's clock | Delay | Loss, by the sheet | Ours |
|---|---|---|---|
| 100 kHz | 2.6 ms | 0.5 dB | 0.4 dB |
| 200 kHz | 1.3 ms | 1.4 dB | 1.4 dB |
| 645 kHz | 0.40 ms | nobody says | 7 dB |

- **The loss** goes on as one pole at 324 kHz does, fitted to the two values. If a real chip loses less there, its notches are deeper at the top of the sweep than ours.
  The manual draws the notch at 1 ms, 500 Hz, down to the bottom of its graph and says that such a tone "will not be heard at the output". Ours is there 11.5 dB below what goes in, with ENHANCE down. Without the assumed loss it would be 16 dB below. The graph has no scale and looks calculated, so it doesn't settle the loss.
- **The treble** lost within the chip stays the same share of the clock as the sheet has it at 10 to 100 kHz. At 645 kHz none of it can be heard then. A real chip may lose some.
- **A soft sound** is bent about half as much as the sheet says: 0.46 % at 0.5 V. From 0.7 V up it is [within 29 %](bucket-brigade.md#what-it-does).

## Decisions

| Question | Choice | Why |
|---|---|---|
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions) |
| The CONTROL jack | controllers 4 and 11 over MIDI move MANUAL | a pedal there takes MANUAL's place in the original |
| Hiss | none | THRESHOLD is there to hide it. Here it only quiets the effect, and starts all the way up |
| How quickly the op-amps' outputs go at most, in the sound path | counted in the two that get loud sounds, IC1A and IC1B | a tone of 12 kHz at full scale asks for more than they can |
| How many times the host's rate? | eight | in steps twice as long the speed limit is lost where a loud high note turns round, and more folds back |
| A pause | the sweep and the chip's clock go on while the effect rests, the circuits stay as they are, and the chip begins empty | the sound after it is then the same whatever the host's block size |
| Mono or stereo? | two sound paths with a threshold each, one sweep | a wide sound stays wide |
| A lamp | ours | it has to show its state |

## What was checked

By the tests in `crates/synth-dsp/src/fx/widest_tests.rs` and `bucket_tests.rs`, `scripts/ada_circuit.py` and `plugins/flangean79/checks.sh`:

- **The sound path against ngspice,** a simulator that shares no code with ours, from a netlist typed from the drawing a second time: small sounds with a steady delay of 2 ms and what goes round are within 0.3 % of what went in. Loud tones up to 12 kHz are as loud within 0.5 %, in the steps that the effect has at 48 kHz and in those at 44.1. Of their harmonics, those less than 40 dB below the tone are within 0.3 dB up to 8 kHz and within 0.6 at 12. Weaker harmonics are further off.
- **The lists of parts against that netlist,** both in ngspice: 0.00 dB apart from 30 Hz to 8 kHz.
- **The threshold against ngspice:** the volts at the transistor within 0.02 V. **The triangle:** its speed within 0.4 %, its ends within 0.02 V. The whole effect turns as often as SPEED says, within 0.5 %. **The volts that MANUAL and RANGE make of it** at the clock's transistor: within 0.01 V, standing still and after a jump of MANUAL.
- **A microvolt** more or less in the circuit's input changes at most 0.02 mV.
- **What could throw it off:** noise far over full scale with the knobs jumping, at 8, 48 and 384 kHz. Every sample of the sound path was solved. The threshold's circuit missed up to 0.05 % of them when the host's rate has a tone at half of it, at full scale or ten times that; the sound stays finite.
- **A pause:** sounds with silence between them come out the same in blocks of 1 to 4096 samples, at 44.1, 48 and 96 kHz. A tone of 1.5 kHz at 0.3 of full scale is at most -126 dB of full scale apart, also when the effect rests in small blocks and plays on in big ones. After two seconds of a lopsided wave of 110 Hz at full scale it is at most -105 dB.
- **Folding:** high notes at full scale bring back tones that the original hasn't got. The amplifier before the chip makes them up to 12 times as loud, and they clip there. This is the loudest such tone, against the note, at 44.1 and 48 kHz with ENHANCE at half and MANUAL at seven places; what the chip itself folds is left out:

  | The note | at full scale | at 0.3 of it | at 0.1 |
  |---|---|---|---|
  | 5 kHz | -61 dB | -107 dB | -109 dB |
  | 8 kHz | -33 dB | -92 dB | -104 dB |
  | 12 kHz | -31 dB | -78 dB | -98 dB |

  The loudest of them is at -48 dB of full scale. A note of 1 kHz at full scale brings back -171 dB. For saws at full scale, all that is folded together is -82 dB or less of the whole sound up to 440 Hz, -62 at 890 Hz and -56 at 1.8 kHz, with MANUAL from 0.4 up. With MANUAL all the way down it is up to -51, and what the chip itself folds is then at least 12 dB louder.
- **Loudness** with pink noise: 3.3 dB quieter than what comes in at EVEN and 3.7 at ODD; with ENHANCE at half 1.7 and 2.1 quieter, and all the way up 8.5 and 7.3 dB louder. The loudest low note at full scale comes out at 1.0 times full scale with ENHANCE down, 2.0 at half and 3.0 all the way up.
- **Cost,** in percent of one core of an M5 Pro. Measured while the Mac was busy, so on a quiet one it takes less:

  | Host's rate | Whole sweep, a chord | Delay held at its shortest | Full-scale white noise, whole sweep and shortest |
  |---|---|---|---|
  | 48 kHz | 11 to 12 | 16 to 18 | 28 to 36 |
  | 96 kHz | 13 | 18 to 19 | 34 to 41 |
  | 192 kHz | 13 | 19 | 38 to 44 |
  | 384 kHz | 21 | 26 to 27 | 56 to 62 |

  The clock's own pace is what the short delays cost: 1.3 million samples a second for each side.

**What this doesn't show:** nobody has heard it or tried it in Logic. It isn't compared with a real one. Thirty-five recordings of a real one, some with the dry sound, were once at Mode Zero; the links are dead, and no other recording was found that has its dry sound and may be used.
