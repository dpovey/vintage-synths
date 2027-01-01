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

## Assumed

- **How loud a sound the chip takes at 9 V.** The MN3205's sheet has its distortion at 5 V. The MN3207's, of the same family, lets twice as much in at 10 V; so ours clips at 1.64 V, 1.78 times the 5 V figure.
- **The MN3102's gates** turn at half their supply, 60 ns late, with 5 pF at the input. With gates twice as slow or twice as fast, other thresholds or 8 V, the shortest delay goes from 17.6 to 19.5 ms and the middle one from 222 to 228. The longest is set by the service notes' trimmer.
- **The transistors' gain is 300,** and the chip's output rests at 4.5 V. A gain of 200 takes 0.4 dB from the echo at 250 Hz and 1.9 dB at 2.8 kHz; one of 400 gives 0.2 and 1.0 dB. An output at 3.5 V takes 0.2 and 1.9 dB.
- The NE570's amplifiers rest at 3 V, by its data sheet's 1.8 V and 30 kΩ, and go 2 V down and 5 V up; the 4558's stop a volt from either end of the supply.
- The trimmers stand where the service notes put them: the clock for 146 µs; the chip's bias and the two outputs' balance in their middles, where ours has the least distortion and no clock left.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Which edition | 1982, with the MN3205 | its sheet has a battery's voltage and so slow a clock. The MN3005's is for 14 to 16 V only, and Boss picked those for the DM-2 by hand. The circuit round them is the same, so a switch between the two would only switch between numbers that we made up |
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
| Echo of 5 mV to 1 V at 120 Hz to 1 kHz: level | within 0.07 dB |
| its second and third harmonic | within 1 dB where they are less than 36 dB down, else within 4 |
| Dry sound, 0.1 to 3 V, 60 Hz to 10 kHz: level | within 0.02 dB; 0.3 dB softer once the first amplifier cuts the tops off |
| Both knobs at seven settings | within 1 % |
| Eight echoes, 60 ms apart, at four settings of INTENSITY | within 0.2 dB for the first four, 1.5 dB for the eighth, for echoes above a millivolt |
| The foot switch's 1, 6 and 20 dB, off and on | within 2 ms |

One harmonic is further off: the second of a 5 mV tone at 120 Hz is 44 dB down where ngspice has 36, which is 15 µV. And a dry tone of 1 V at 2 kHz just reaches the first amplifier's end, which is softer in ours: its third harmonic is 35 dB down instead of 45.

**Against the service notes:** 17.9 to 299 ms, where they say 20 to 300.

**Runaway.** Each setting was judged from its 50th to its 100th round, as a dying echo can still grow at the tenth, with soft tones of five pitches from 400 Hz to 2 kHz and loud ones of 1.4 and 1.7 kHz. The echo goes on by itself from so much of INTENSITY:

| Delay | 18 ms | 35 | 60 | 120 | 200 | 298 |
|---|---|---|---|---|---|---|
| Earliest of them | 50 % | 50 % | 50 % | 67 % | 76 % | 89 % |

A pitch of 1.4 to 2 kHz runs away first, as the filters let it through loudest. With a long delay the slow clock takes some of that treble at each round. All the way up it settles between -10 and -3 dBFS rms, with ECHO all the way up too. Its tops then reach +2.6 dBFS, and +4.2 while a loud note still goes in. What holds it is the chip's clipping and the compander's amplifiers. From 8 to 384 kHz the level is the same within 0.1 dB. It starts by itself as well: in complete silence, out of the rounding of its sums, within 0.5 s at 18 ms of delay, 1.4 s at 50 and 4.8 s at 120. At 250 ms it doesn't in 20 s, neither in silence nor with noise of up to -40 dBFS, and takes a note. The original may start there from its own hiss, which ours leaves out.

Below that point the host is told a length of tail; the echoes are 60 dB down after about half of it. Hosts that use Audio Units are told when the tail changes.

**Delay:** noise comes back after 18.4, 50.4, 123.4, 250.4 and 298.4 ms where 18, 50, 123, 250 and 298 were set; the 0.4 ms are the filters'.

**Folding back:** a tone of 3 kHz at full scale leaves nothing else above 74 dB below it; one of 5 kHz, 62 dB. Three times full scale at 5 kHz, 52 dB.

Beside that: noise far too loud stays within 4 times full scale at 8 to 384 kHz, no circuit misses a sample, and nothing is left behind; the usual rates agree within 0.1 dB, for the dry sound and for the echo; a microvolt at the input changes the output by less than one. The foot switch bends a steady tone of 110 Hz up to 2.4 times as sharply as it is bent anyway, the knobs less than 1.5 times.

It takes 4.6 % of one core of an M5 Pro for a guitar, 5.5 % with the shortest delay running away, 8.2 to 8.7 % for loud noise, and 0.2 % at rest, at 48 kHz, as the plug-in.

## Not done

- Nobody has heard it, neither by itself nor beside a real one, and it hasn't been tried in Logic.
- The chip's hiss and the clock's leakage are left out.
- The first edition's MN3005 is not among its settings.
- What a battery that runs down does to the clock and the chip.
