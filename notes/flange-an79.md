# Flange-An79: how it is made

An effect plug-in based on the A/DA Flanger: a delay chip whose clock goes from 35 kHz to 1.29 MHz in one sweep. How to use it is in the [manual](../plugins/flangean79/README.md).
Diagram: [flange-an79-flow.html](flange-an79-flow.html); select a box for what the original does and what ours does.

The name: An for Analog/Digital Associates, 79 for the date on the drawing that it follows, 13 October 1979. The pedal itself was first sold in 1977.

## Sources

| Source | Gives |
|---|---|
| The maker's drawings of revisions 3 and 4, in the archive at [moosapotamus.net](https://moosapotamus.net/2012/01/a-da-flanger-sad1024/) | every part's name and what it is joined to, and the kinds of chips. No values |
| The maker's calibration sheet, in the same archive | the clock's two ends, where the triangle's top belongs, and that ENHANCE all the way up stays just short of singing |
| The owner's manual, in the same archive | 14 to 0.4 ms, 0.04 to 10 turns a second, 20 Hz to 16 kHz, ±1.6 dB, 0.5 MΩ in, 2 kΩ out; the front with its settings |
| A list of parts in the same archive, read off one real board of revision 3 that had been changed | values |
| [Charlie Barth's list](https://moosapotamus.net/wp-content/uploads/2023/11/ADAflangerBOM.pdf) for his copy | values |
| Panasonic's data sheet of the [MN3010](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3010.pdf) | the delay chip |
| The data sheets of the RC3403, LM324, MC1458, CD4007, CD4047 and 2N4393 | the op-amps' speed and ends, the clock, the transistor that quiets the sound |

## Which version

Ours is **revision 3**, the maker's drawing 1081 of 13 October 1979 as revised in July 1980. The list from a real board is of that revision; nothing of the kind was found for revision 4. Both revisions have the MN3010.
The first units, of 1977 and 1978, had an SAD1024A, by [Premier Guitar](https://www.premierguitar.com/stompbox-classics-a-da-flanger); no maker's drawing of those was found.

### Where the two lists differ

The drawing has no values, and the two lists contradict each other. The maker's own figures decide: the clean sound has to be even from 20 Hz to 16 kHz.

| Hz | 30 | 100 | 300 | 1 k | 3 k | 8 k | 16 k |
|---|---|---|---|---|---|---|---|
| Barth's values, dB | -3.4 | -2.3 | -2.9 | -5.3 | -5.0 | -2.8 | -2.6 |
| the board's values, dB | -44.9 | -34.5 | -25.7 | -18.6 | -14.8 | -13.9 | -14.4 |

With Barth's values it stays within ±1.5 dB of its middle; the manual says ±1.6 dB.

| Part | Ours, as Barth's | The board's |
|---|---|---|
| C1, R3 | 10 nF, 2.7 k | 100 nF, 4.7 k |
| R10, C7 | 27 k, 470 nF | 47 k, 4.7 nF |
| R32, R33 | 22 k | 2.2 k |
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

The [solver](circuit-solver.md) plays two circuits from their parts, both in [`circuits/flangean79`](../circuits/flangean79): the whole sound path, at four times the host's rate, and the threshold. The sweep is formulas, and the clock a table from ngspice.

| Part | Values | Ours |
|---|---|---|
| Input (IC1A) | twice as loud below and 13 times above 6 kHz | the circuit |
| Four diodes | hold loud sounds behind 20 k | the circuit. Two in a row are one diode of twice the volts |
| Sum (IC1B) | the sound, and what comes round through ENHANCE | the circuit |
| Delay chip (IC8) | two rows of 512 stages in turns | [a model of it](#the-delay-chip) |
| After it (IC2C, IC1C) | takes the clock out; turns the sound over or not, by the EVEN/ODD switch | the circuit. The switch takes 10 ms to go over, where a real one clicks |
| Quieting (Q1) | a transistor that shorts the delayed sound | the ohms that the volts at its gate give it |
| Way round (IC1D) | 22 k, 68 k, 1.5 nF and 510 pF take the treble out, then T2 and ENHANCE | the circuit |
| Mixer (IC2B) | dry and delayed by 68 k each, with the treble taken back down | the circuit |
| THRESHOLD (IC3A, IC3B) | makes the sound up to 13,000 times as loud, turns it over, and holds the lower of both for 48 ms | the circuit |
| Supply | 15 V and half of it | steady |

Two of the chip's four outputs have sound at any moment and the other two rest. So half the resistors behind them see it.

**Even and odd.** At EVEN the delayed sound comes back the right way up: peaks at 0, 1, 2 times one over the delay. At ODD it comes back upside down, and the peaks are halfway between. What goes round is turned over too.

**ENHANCE.** All the way up a sound takes 2.1 s to fall by 60 dB at the longest delay, and 0.4 s at the shortest. It never sings by itself.

**THRESHOLD.** What falls below it loses the delayed sound, by about 41 dB; the clean sound stays. All the way down, a tone of 200 Hz at -20 dB of full scale opens it and one at -50 dB doesn't. All the way up, one at -50 dB does and one at -94 dB doesn't.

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
- **The treble** lost within the chip stays the same share of the clock as the sheet has it at 10 to 100 kHz. At 645 kHz none of it can be heard then. A real chip may lose some.
- **A soft sound** is bent about half as much as the sheet says: 0.46 % at 0.5 V. From 0.7 V up it is [within 29 %](bucket-brigade.md#what-it-does).

## Decisions

| Question | Choice | Why |
|---|---|---|
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions) |
| The CONTROL jack | controllers 4 and 11 over MIDI move MANUAL | a pedal there takes MANUAL's place in the original |
| Hiss | none | THRESHOLD is there to hide it. Here it only quiets the effect, and starts all the way up |
| How quickly the op-amps' outputs go at most, in the sound path | left out | a tone at full scale asks for more from 7 kHz up |
| Mono or stereo? | two sound paths with a threshold each, one sweep | a wide sound stays wide |
| A lamp | ours | it has to show its state |

## What was checked

By the tests in `crates/synth-dsp/src/fx/widest_tests.rs` and `bucket_tests.rs`, `scripts/ada_circuit.py` and `plugins/flangean79/checks.sh`:

- **The sound path against ngspice,** a simulator that shares no code with ours, from a netlist typed from the drawing a second time: small sounds with a steady delay of 2 ms and what goes round are within 1.3 % of what went in. Loud tones are as loud within 0.5 %, and their harmonics within about 0.3 dB.
- **The lists of parts against that netlist,** both in ngspice: 0.00 dB apart from 30 Hz to 8 kHz.
- **The threshold against ngspice:** the volts at the transistor within 0.02 V. **The triangle:** its speed within 0.4 %, its ends within 0.02 V. The whole effect turns as often as SPEED says, within 0.5 %.
- **A microvolt** more or less in the circuit's input changes at most 0.02 mV.
- **What could throw it off:** noise far over full scale with the knobs jumping, at 8, 48 and 384 kHz. Every sample was solved.
- **Folding:** a tone of 5 kHz at full scale brings back -57 dB, with ENHANCE at half -53; at 0.3 of full scale -112, and 1 kHz -171.
- **Loudness** with pink noise: 3.4 dB quieter than what comes in at EVEN and 3.7 at ODD; with ENHANCE at half 1.7 and 2.1 quieter, and all the way up 8 and 7 dB louder.
- **Cost,** in percent of one core of an M5 Pro, on a busy Mac:

  | Host's rate | Whole sweep, a chord | Delay held at its shortest | Full-scale white noise, whole sweep and shortest |
  |---|---|---|---|
  | 48 kHz | 7 to 8 | 14 to 15 | 20 to 28 |
  | 96 kHz | 8 | 15 to 16 | 27 to 38 |
  | 192 kHz | 12 to 14 | 19 to 20 | 45 to 57 |
  | 384 kHz | 19 to 22 | 25 to 28 | 71 to 85 |

  The clock's own pace is what the short delays cost: 1.3 million samples a second for each side.

**What this doesn't show:** nobody has heard it or tried it in Logic. It isn't compared with a real one. Thirty-five recordings of a real one, some with the dry sound, were once at Mode Zero; the links are dead, and no other recording was found that has its dry sound and may be used.
