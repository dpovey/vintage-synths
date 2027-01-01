# Echo-Bo81: how it is made

An effect plug-in based on the Boss DM-2 Delay, as built from 1982 on: one delay chip with a compander round it, and feedback. How to use it is in the [manual](../plugins/echobo81/README.md).
The name: Bo for Boss, 81 for the year of the pedal's first service notes. Diagram: [echo-bo81-flow.html](echo-bo81-flow.html); select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| Boss's [service notes](https://archive.org/details/lost_manuals_Boss--DM-2--service--ID10964), first edition, 25 June 1981 | the whole circuit with its values, with an MN3005; 20 to 300 ms; the clock set to 146 µs at its slowest |
| the second edition, 25 August 1982, for serial numbers from 182000 | the same with an MN3205 |
| data sheets of the [MN3205](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3205.pdf) and the [MN3005](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3005.pdf) | [the delay chip](bucket-brigade.md) |
| the data sheet of the NE570 | [the compander](compander.md) |

**Two readings.** The plug-in's [parts list](../circuits/echobo81/sound.txt) was typed from the second edition, and the [netlist](../scripts/pedal_echo_circuit.py) for ngspice from the first. The two drawings agree in every part that a sound goes through. They differ in three places:

| Part | 1981 | 1982 | Ours |
|---|---|---|---|
| delay chip and its clock | MN3005, MN3101 | MN3205, MN3102 | 1982 |
| R2, in the line from the adaptor | 100 Ω | 330 Ω | left out: the supply is 9 V |
| R19 and R20, at the chip's outputs | to the chip's supply | to ground | 1982 |

We found no recording of a real one beside its dry sound. [EGFxSet](https://zenodo.org/record/7044411), which has other pedals, has none of it.

## The circuit

[`pedal_echo.rs`](../crates/synth-dsp/src/pedal_echo.rs) has the order of things and [`circuits.rs`](../crates/synth-dsp/src/pedal_echo/circuits.rs) the circuits and the clock.

| Part | What it does | Ours |
|---|---|---|
| First amplifier | a transistor, and half a 4558 that lifts the treble, by 14 dB at 5 kHz. This is the dry sound too | the circuit, with the transistor and the amplifier's ends |
| Compressor, half an NE570 | into half as many decibels; the echo that comes back joins at its input | [the compander block](compander.md) |
| Low-pass | three poles round a transistor | the circuit |
| Delay chip | 4096 stages | [the chip block](bucket-brigade.md) |
| Low-pass | five poles round two transistors | the circuit |
| Expander, the other half | stretches the sound again | the compander block |
| Foot switch | a transistor between the expander and both knobs, which 47 nF open and shut slowly | a resistance that follows the capacitor's volts |
| INTENSITY, ECHO | back to the compressor, and on to the last amplifier | the circuit: both pots hang on one wire and load each other |
| Last amplifier | adds the echo to the dry sound, and takes the treble back down | the circuit, with its ends |
| Clock | an MN3102 | a curve through what ngspice makes of it, within 0.01 % at its eight points: it is too fast to be solved here |

The chip and what follows run at 80 kHz or more, and what comes before it, with the dry sound, at 160 kHz or more.

## The chip on a battery

The chip block has the MN3205 at 5 V. Its sheet also has curves over the supply, and the pedal's chip follows them to 9 V:

| | 5 V | 9 V | Ours at 9 V |
|---|---|---|---|
| Input at 2.5 % of distortion | 0.5 V rms | 1.0 V | 4.0 % at 1.0 V: its clipping is moved to twice the level, but not what makes its even harmonics, and so the whole fits the sheet's curve over the supply best |
| 3 dB down with a clock of 40 kHz | 8.3 kHz | 11.2 kHz, drawn on from where the curve ends, at 8.3 V and 10.9 kHz | 11.2 kHz |
| Gain | 0 dB by the table; the curve over the supply reads 0.6 dB | 1.0 dB | 0.9 dB |

## Assumed

- **A typical chip.** The MN3205's sheet lets its gain be 4 dB more or less; [what that does to the runaway](#what-was-checked).
- **How much treble the chip takes at a slow clock.** The sheet contradicts itself: with a clock of 10 kHz, one of its curves has 1 kHz at -0.5 dB and another at about +0.9. Ours follows the first.
- **The chip at 300 ms.** The sheet's clock goes from 10 to 100 kHz, which is 205 to 20 ms; the pedal's goes down to 6.8 kHz.
- **The MN3102's gates** turn at half their supply, 60 ns late, with 5 pF at the input. With gates twice as slow or twice as fast, other thresholds or 8 V, the shortest delay goes from 17.6 to 19.5 ms and the middle one from 222 to 228. The longest is set by the service notes' trimmer.
- **The transistors' gain is 300,** and the chip's output rests at 4.5 V: by the sheet's curve at 5 V it is at about half the supply where the chip's input is set for the least distortion. A gain of 200 takes 0.4 dB from the echo at 250 Hz and 1.9 dB at 2.8 kHz; one of 400 gives 0.2 and 1.0 dB. An output at 3.5 V takes 0.2 and 1.9 dB.
- The NE570's amplifiers rest at 3 V, by its data sheet's 1.8 V and 30 kΩ, and go 2 V down and 5 V up; the 4558's stop a volt from either end of the supply.
- The trimmers stand where the service notes put them: the clock for 146 µs; the chip's bias and the two outputs' balance in their middles, where ours has the least distortion and no clock left.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Which edition | 1982, with the MN3205 | its sheet has curves up to a battery's 9 V. The MN3005's is for 14 to 16 V only, and Boss picked those for the DM-2 by hand. The circuit round them is the same, so a switch between the two would only switch between numbers that we made up |
| REPEAT RATE | to the right is faster, as on the original; the panel shows milliseconds | |
| SYNC | as in the other echoes: note lengths, halved or doubled until they fit | the original has none |
| INTENSITY all the way up | runs away, as the circuit does, and the host is told that the sound doesn't end | |
| The foot switch | cuts the echo before both knobs, so that its tail ends with it | as in the original |
| Full scale | 1 V at the input jack | as in the other pedals here |
| Stereo | both sides are added | the original has one input and one output |
| Hiss? | none, though the blocks can do it | the effect would never rest |

## What was checked

**Against ngspice,** whose netlist has the compander's own transistors, and an ideal delay line with the chip's curve:

| | Ours against ngspice |
|---|---|
| Small sounds at five places, 60 Hz to 3.6 kHz | within 0.1 dB |
| at 5 kHz, where the echo is 50 dB down | 0.6 dB softer |
| Echo of 5 mV to 1 V at 120 Hz to 1 kHz: level | within 0.05 dB |
| its second and third harmonic | within 1 dB where they are less than 36 dB down, else within 4 |
| Dry sound, 0.1 to 3 V, 60 Hz to 10 kHz: level | within 0.02 dB; 0.3 dB softer once the first amplifier cuts the tops off |
| Both knobs at seven settings | within 1 % |
| Eight echoes, 60 ms apart, at four settings of INTENSITY | within 0.1 dB for the first four, 1.1 dB for the eighth, for echoes above a millivolt |
| The foot switch's 1, 6 and 20 dB, off and on | within 2 ms |

One harmonic is further off: the second of a 5 mV tone at 120 Hz is 44 dB down where ngspice has 36, which is 15 µV. And a dry tone of 1 V at 2 kHz just reaches the first amplifier's end, which is softer in ours: its third harmonic is 35 dB down instead of 45.

**Against the service notes:** 17.9 to 299 ms, where they say 20 to 300.

**Runaway.** Each setting was judged from its 50th to its 100th round, as a dying echo can still grow at the tenth, with soft tones of 1, 1.4 and 1.7 kHz and loud ones of the last two. The echo goes on by itself from so much of INTENSITY:

| Delay | 18 ms | 35 | 50 | 60 | 120 | 200 | 298 |
|---|---|---|---|---|---|---|---|
| Ours, a typical chip | 50 % | 51 % | 54 % | 54 % | 64 % | 71 % | 84 % |
| A chip 4 dB louder | | | 16 % | | 20 % | | 30 % |
| 4 dB softer | | | 98 % | | 99 % or never | | 99 % or never |
| No treble lost in the chip | | | 46 % | | 53 % | | 58 % |

A pitch of 1.4 to 1.7 kHz runs away first, as the filters let it through loudest. With a long delay the slow clock takes some of that treble at each round; how much is the sheet's contradiction above, and the last row is its far end. INTENSITY comes at 40 %, from where every delay's echo dies.

**How loud.** With INTENSITY and ECHO all the way up it settles between -3 and -8 dBFS rms, the same within 0.1 dB from 8 to 384 kHz. Its highest peaks, among ten delays, six pitches from 60 Hz to 1 kHz and notes of 50 and 300 ms:

| What goes in | Peak |
|---|---|
| nothing, while REPEAT RATE goes from end to end | +6.4 dBFS |
| a square wave at a quarter of full scale | +5.3 |
| at half | +6.8 |
| at full scale | +9.4 |
| at 4 and at 30 times full scale | +11.1 |
| noise at 30 times, every knob jumping, at a host's 8 kHz | +12.0 |

A low note held longer gets higher: a square wave of 30 to 45 Hz for 1.5 s, with a delay of 22 ms, +5.9, +8.1 and +10.4 for the three loudnesses up to full scale. The manual has these, rounded.

The chip's clipping and the compander's amplifiers hold the echo, and the last amplifier's ends, at 3.5 V, hold the sum.

**How it starts.** In silence it stays silent: new, after a host's reset, after a rest, and when INTENSITY is turned up meanwhile. It starts at rest, with the compressor's output at the -31 µV that the NE570's offset gives it in ngspice, and wakes when something louder than 2 µV goes in. Noise at -80 dBFS starts a runaway within 0.2 s at 18 ms of delay, 0.5 at 50, 1.7 at 120 and 6.8 at 250. At 250 ms noise at -40 dBFS doesn't in 20 s, as it holds the compander's gain down; a note does. The original starts from its own hiss.

Below that point the host is told a length of tail; the echoes are 60 dB down after a third to a half of it. Hosts that use Audio Units are told when the tail changes.

**Delay:** noise comes back after 18.4, 50.4, 123.4, 250.4 and 298.4 ms where 18, 50, 123, 250 and 298 were set; the 0.4 ms are the filters'.

**Folding back:** a tone of 3 kHz at full scale leaves nothing else above 74 dB below it; one of 5 kHz, 62 dB. Three times full scale at 5 kHz, 52 dB.

Beside that: noise far too loud stays within 4 times full scale at 8 to 384 kHz, no circuit misses a sample, and nothing is left behind; the usual rates agree within 0.1 dB, for the dry sound and for the echo; a microvolt at the input changes the output by less than one. The foot switch bends a steady tone of 110 Hz up to 1.7 times as sharply as it is bent anyway, the knobs less than 1.5 times.

It takes 4.1 % of one core of an M5 Pro for a guitar, 5.0 % with the shortest delay running away, 7.4 % for loud noise, and 0.1 % at rest, at 48 kHz, as the plug-in.

## Not done

- Nobody has heard it, neither by itself nor beside a real one, and it hasn't been tried in Logic.
- The chip's hiss and the clock's leakage are left out.
- The first edition's MN3005 is not among its settings.
- What a battery that runs down does to the clock and the chip.
