# Chorus-Bo85: how it is made

An effect plug-in based on the Boss DC-2 Dimension C: a sound mixed with two delayed copies of itself, whose delays move in opposite directions. How to use it is in the [manual](../plugins/chorusbo85/README.md).
The name: Bo for Boss, 85 for the year that it was first sold, in December, by Aion's document below. Diagram: [chorus-bo85-flow.html](chorus-bo85-flow.html); select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| the [factory drawing](https://generalguitargadgets.com/wp-content/uploads/BossDC-2.gif): "the drawing" | every part and value, the chips' names, the switches |
| Aion's [trace](https://aionfx.com/app/files/docs/blueshift_documentation.pdf) of the pedal: "the trace" | the same circuit a second time, and when it was sold |
| data sheets of the [NE570](https://www.onsemi.com/download/data-sheet/pdf/ne570-d.pdf), the [MN3207](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3207.pdf) and the [BA728](https://elparts.mekweb.eu/ds/BA728F.pdf), a sister of the pedal's BA718 | [the compander](compander.md), [the delay chip](bucket-brigade.md), how slow the clock's amplifier is |
| a [forum post](https://forum.fractalaudio.com/threads/mother-of-all-effect-emulation-boss-dc-2-dimension-c-chorus.61780/) by somebody who matched a real one by ear | a hint of its speed and delay |

We found no recording of a DC-2 or a Dimension D beside its dry sound that we may use, and no measurements.

## The circuit

[`dimension_circuit.rs`](../crates/synth-dsp/src/fx/dimension_circuit.rs) has the circuits; the chips are blocks of their own.

| Part | What it does | Ours |
|---|---|---|
| Input, half an op-amp | a follower | the circuit |
| Treble lift, the other half | makes the treble louder, and turns the sound over. While the effect is on, a transistor lets 100 k and 1 µF in, which makes it 2.5 dB quieter | the circuit, always with the effect on |
| Compressor, half an NE570 | makes quiet sounds louder, into half as many decibels. Two Zener diodes back to back stop what is too loud for the chips | [the compander block](compander.md), and a limit at 2 V |
| Low-pass | three poles round a follower, and a follower for each chip | the circuit |
| Two MN3207 | 1024 stages each, on clocks that go in opposite directions | [the chip block](bucket-brigade.md), at the pedal's 6.7 V |
| Two more low-passes, two expanders | the two halves of another NE570 stretch each copy again | the circuit and the block |
| Two outputs | each adds the dry sound, the dry bass once more and one copy, and takes the treble back that was lifted; and it gets the other output's treble, upside down | the circuit |
| With one plug | a transistor lets the second copy into the first output too | the MONO switch, which fades in 20 ms |
| Triangle and clocks | [below](#the-clocks) | the triangle step by step; the clock as a curve |

It runs at double the host's rate up to 48 kHz, and at the host's own above 80.

### Which way up

Followed through every stage of the drawing. "−" turns the sound over.

| Path | Stages | Arrives at the output amplifier |
|---|---|---|
| dry | treble lift − | upside down |
| delayed | treble lift −, compressor −, chip +, expander − | upside down |

So **dry and delayed add,** and the output amplifier, which turns everything over, gives both the right way up. The other output's sound comes in through 3.3 nF to the same amplifier, so it leaves upside down: what both have alike gets weaker in the treble, and what differs gets stronger.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| The resistor before the second clock | the drawing: 4.7 k. The trace: 5.6 k, as before the first | 4.7 k | it is what the maker drew, and with it the two delays cover nearly the same range |
| The triangle's capacitor | the drawing: two of 10 µF end to end, 5 µF. The trace: 4.7 µF | 5 µF | the same part in practice; 6 % in speed |
| The op-amps | the drawing: BA718 or M5218. The trace: other, faster ones | BA718 | its slowness is part of what sets the clock |
| The delay chips | the forum post: MN3007 and MN3101. The drawing and the trace: MN3207 and MN3102 | MN3207 | two against one |

### The clocks

A triangle of 0.27 to 0.76 Hz goes to an amplifier whose gain the buttons set, and from there to one chip's clock; a second amplifier turns it over for the other's. What the plug-in makes of it:

| Button | Hertz | First chip, output A | Second chip, output B |
|---|---|---|---|
| 1 | 0.27 | 3.3 to 6.9 ms | 2.9 to 6.8 ms |
| 2 | 0.27 | 2.4 to 7.5 | 1.3 to 7.3 |
| 3 | 0.56 | 3.3 to 6.9 | 2.8 to 6.8 |
| 4 | 0.76 | 3.2 to 6.9 | 2.8 to 6.8 |

Each clock is an oscillator too fast to be solved beside the sound, so ngspice played it at 13 control volts, and ours goes in straight lines between them.
**This is the least certain part.** Nothing measured pins it down, and ngspice shows how much hangs on parts that no drawing gives:

| If | the delay in the middle changes by |
|---|---|
| the transistor's base is 30 mV higher or lower than its data sheet's typical 0.62 V | about 10 % |
| the wiring adds 10 pF to the oscillator's 100 | 8 % more |
| the op-amp is 1.5 times as fast | 6 % less, and 13 to 20 % at the slow end |

The person on the forum came to 0.305 Hz, 5.0 ms and a plain triangle for a real one, near our 0.27 Hz and 5.1 ms.

## Assumed

- The Zener diodes, sold as 3 V, give in at 2 V, as only microamperes flow.
- The NE570's amplifiers get to 2 V below and 5 V above their rest.
- The MN3207 clips at 1.3 V: its sheet has 1.0 at 5 V and twice that at 10, and the pedal gives it 6.7.
- The clock chip's gates turn at half their supply, 100 ns late.
- Digital full scale is 1 V at the jack, as in [Phase-Se68](phase-se68.md#decisions).

## Decisions

| Question | Choice | Why |
|---|---|---|
| Stereo in? | no: the sum of both sides goes in | the pedal has one input, and its two outputs are what makes it wide |
| Two buttons at once? | not offered | the drawing allows it, and what a player did with it isn't in our sources |
| Off | the sound unchanged | the pedal's own dry path is nearly flat |
| Hiss? | none, though the blocks can do it | the effect would never rest |
| A level knob? | no | the original has none |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

## What was checked

Against ngspice, where the netlist was typed a second time from the drawing, with the compander's own transistors and ideal delay lines with the chip's curve for the chips (`dimension_tests.rs`, [`dimension_circuit.py`](../scripts/dimension_circuit.py)):

| | Ours against ngspice |
|---|---|
| Volts at both outputs, 110 Hz to 1 kHz, stereo and mono | within 0.2 % of what goes in |
| The same at 2.5 and 5 kHz | up to 6.3 % of what goes in, with one plug at 5 kHz, where that is 0.3 dB. The chips' own loss of treble, which the ideal lines don't have and an expander doubles, is estimated at 0.2 to 0.35 dB there |
| Nine tones of 10 mV, 0.3 and 1 V at 110 Hz to 1 kHz: level | within 0.2 % |
| their second and third harmonics | within 1 dB where they are less than 50 dB below, and 3.5 dB down to 60 |
| The control volts, all four buttons | within 0.01 V, and 0.4 % of the speed |

Beside that (`dimension_tests.rs`): a microvolt at the input changes the output by less than a microvolt; noise far too loud with the buttons jumping stays within 11 V at 22 to 192 kHz and leaves nothing behind; the usual rates agree within 0.01 dB; changing buttons bends a steady tone up to twice as sharply as the sweep alone, and the MONO switch no more than it; both are silent by themselves; after 2 s it is silent.
What folds back from loud, high tones is 76 dB below them or lower.

It takes 3.2 to 4.0 % of one core of an M5 Pro for a guitar, a chord or loud noise, and 0.2 % at rest, at 48 kHz, as the plug-in.

**The gain cells' offset can go either way.** Each of the three cells bends the sound a little by an offset that differs from chip to chip, and what they add partly cancels with what the delay chips add. Ours has the data sheet's typical size and one sign for all three; with the other sign the second harmonic of a low note would be up to 15 dB lower.

## Not done

- Nobody has heard it beside a real one, and it hasn't been tried in Logic.
- The chips' hiss and the clocks' leakage are left out.
- How the foot switch fades is left out.
