# Chorus-R79: how it is made

An effect plug-in based on the Roland Dimension D, model SDD-320: two channels, each with one short delay, whose delayed sounds go to both sides. How to use it is in the [manual](../plugins/chorusr79/README.md).
The name: R for Roland, 79 for the year on its service notes, 30 October 1979. Diagram: [chorus-r79-flow.html](chorus-r79-flow.html); select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| Roland's [service notes](https://archive.org/details/roland_SDD-320_SERVICE_NOTES), second printing: "the notes" | the drawing with every value, the board with the same values, the delays and speeds of each mode, levels at most stages, a check of the signs |
| data sheets of the [NE570](https://www.onsemi.com/download/data-sheet/pdf/ne570-d.pdf) and the MN3007 | [the compander](compander.md), [the delay chip](bucket-brigade.md) |

We found no recording of one beside its dry sound that we may use, and no measurements but the notes' own.

## The circuit

[`crossed_circuit.rs`](../crates/synth-dsp/src/fx/crossed_circuit.rs) has the circuits; the chips are blocks of their own. Both channels are alike:

| Part | What it does | Ours |
|---|---|---|
| Input amplifiers | bring line level to the unit's own, and turn it over: this is the dry sound | the circuit |
| Treble lift, IC104 | 8 dB quieter at 1 kHz, less so above | the circuit |
| Compressor, half an NE570 | into half as many decibels | [the compander block](compander.md) |
| Low-pass | four poles round two followers | the circuit |
| MN3007 | 1024 stages, at 14 V | [the chip block](bucket-brigade.md), with the data sheet's numbers for 15 V |
| Low-pass | five poles round two followers | the circuit |
| Expander, the other half | stretches it again | the compander block |
| Lowering, IC110 | takes the treble down again: this is the delayed sound | the circuit |
| Output | adds four things, below | the circuit, once for button 4 and once for the others, with a fade of 20 ms between |
| Triangle and clocks | [below](#the-clocks) | the triangle step by step; the clock as a curve |

It runs at double the host's rate up to 48 kHz, and at the host's own above 80.

### Which way up

Each output amplifier adds, by the drawing:

| What | How | Against the dry sound |
|---|---|---|
| the dry sound, 3 dB quieter than without the effect | 1 µF and 10 k | |
| the dry sound's bass once more | below about 230 Hz | the same way up |
| **the other side's** delayed sound | 0.1 µF and 10 k | the same way up |
| **its own** delayed sound, without bass | through an amplifier that turns it over: 0.31 times, with button 4 about once | upside down |

So what both sides have alike of the delayed sounds gets weaker, and what differs gets stronger. Button 4 does more of that, and nothing else sets it apart from 3.
The notes check this with a slow square wave: the negative pulse gets larger "only in mode 4". Ours does the same (`its_own_delayed_sound_is_upside_down`).

### The clocks

A triangle goes to the left channel's clock, and turned over to the right's. Buttons 1 and 2 make it go far and slowly, 3 and 4 less far and faster. Button 1 also puts 3.9 k before both clocks, which makes the delays longer and the sweep narrower.

| Button | One sweep | printed | Delays, with the filters | printed |
|---|---|---|---|---|
| 1 | 3.8 s | 4 s | 8.7 to 12.0 ms | 8 to 12 ms |
| 2 | 3.8 | 4 | 5.0 to 10.0 | 5 to 10 |
| 3, 4, none | 1.8 | 2 | 6.0 to 9.1 | 6 to 9 |

**Several buttons at once.** The notes' board layout shows the four switches as a chain: button 1, when it is in, sends the triangle's square wave to where 1 and 2 need it, and otherwise passes it on to button 2, that one to 3, and 3 to 4. So the lowest button sets the sweep.
Only button 4 has another switch, for how much of a side's own delayed sound is taken away. So 1+4 and 2+4 are new sounds: the sweep of 1 or 2 with the output of 4. 1+2 and 1+3 are the same as 1, 2+3 as 2, and 3+4 as 4.
That fits [Boss's page](https://www.boss.info/products/dc-2w/) on the Dimension D: two more sounds are possible with several buttons.

Each clock is an oscillator of six logic gates, too fast to be solved beside the sound. ngspice played it at five control voltages, and ours is a parabola through them, within 0.01 ms.
**One value is fitted:** the gates turn at 0.462 of their supply. With the usual half all delays would be 1.3 ms longer. The printed delays are read off waveforms, so the 0.2 ms of the filters round the chip are counted in. That one number brings all three printed ranges to within 0.1 ms, but for the short end of button 1: 8.7 for 8 ms. We found no reason for that one.

Button 1's 3.9 k are switched by transistors whose gates move slowly, over 220 k and 1 µF. So the delays take about 24 ms from one range to the other, and ours do too. That keeps the tick that a changed button leaves above 5 kHz under a 220 Hz tone 106 dB below the tone; with a sudden change it is 79 dB below.

## Assumed

- The NE570's amplifiers rest at 7.4 V and stop a volt from either end of their 14 V.
- The transistor that lets the effect in has 300 ohms.
- The comparator of the triangle gives 12.7 V either way, with which the printed 6.8 V of the triangle come out; the drawing has "+13" beside it.
- The other amplifiers stop at 12.5 V.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Full scale | +14 dBm, 5.5 V: the most that the notes allow | a track at the usual −10 dBFS peaks is at the unit's nominal +4 dBm |
| MONO | half the sum of both sides goes into both channels | the original takes the right input alone, and a track would lose its left side. A sound on one side only goes in 6 dB quieter |
| Buttons together | a click lets the others out, Shift keeps them in | the original's buttons do that when pressed one at a time or together |
| OFF | the sound unchanged | the original's own path is flat and as loud |
| Hiss? | none, though the blocks can do it | the effect would never rest; the notes promise over 95 dB between it and the loudest sound |
| Level meter, remote socket, balanced sockets | left out | they don't change the sound |

## What was checked

**It widens a sound and leaves it in place.** The same sound into both sides, beside a plain chorus made of the same parts: the dry sound and one delayed one, as loud as here (`it_keeps_the_sound_in_place`). Twenty tones from 300 Hz to 2.2 kHz; how far the pitch of all of them together is off, rms over time:

| Button | At one side | Both sides together | Summed to mono | Plain chorus |
|---|---|---|---|---|
| 1 | 1.0 cents | 0.20 | 0.26 | 1.1 |
| 2 | 1.5 | 0.23 | 0.29 | 1.6 |
| 3 | 2.0 | 0.12 | 0.12 | 2.2 |
| 4 | 0.8 | 0.17 | 0.19 | 2.2 |

- So one side alone wavers as a plain chorus does, but for button 4, and both together 5 to 18 times less.
- **That holds for many tones together.** A single tone in mono wavers by a quarter to nine tenths less than with the plain chorus, by its pitch; in the middle, half as much (`a_single_tone_still_wavers`, 300 Hz to 1.5 kHz).
- With noise one side is never more than 1 dB louder than the other. What differs between the sides is 7.4 dB below what they have alike, and 4.4 with button 4.
- In mono, pink noise above 30 Hz gets louder and softer by 0.16 to 0.19 dB rms in steps of 50 ms, nearly as with the plain chorus, 0.20 to 0.21.

**Against ngspice,** where the netlist was typed a second time from the drawing, with the compander's own transistors, and ideal delay lines with the chip's curve for the chips (`crossed_tests.rs`, [`crossed_circuit.py`](../scripts/crossed_circuit.py)):

| | Ours against ngspice |
|---|---|
| Volts at both outputs, 55 Hz to 1 kHz, sound in one side or both, with and without button 4 | within 0.35 % of what goes in |
| The same at 2.5 and 5 kHz | up to 1.3 % and 4.2 %. The chips' own loss of treble is in ours only |
| Nine tones of 0.1, 1.7 and 5.5 V at 110 Hz to 1 kHz: level | within 0.2 % |
| their second and third harmonics | within 1.5 dB down to 58 dB below the tone; under that up to 17. Other tones can be further off: at 740 Hz, 1.2 V left and 0.4 right, the third is 57.0 dB below in ngspice and 53.3 in ours |
| The triangle, six settings of the buttons | within 0.3 % in speed and height |

**Headroom:** the delayed sound's harmonics are as far below it at the unit's most, 5.5 V, as at the nominal 1.7. At 110 Hz the third is 25 dB below at either: the compander's small capacitors let its gain follow the wave itself.

Beside that: a microvolt at the input changes the output by less than two; noise far too loud at both sides, with the buttons jumping, stays within 5.1 times full scale at 22 to 192 kHz and leaves nothing behind; the usual rates agree within 0.01 dB; noise into one side comes out of the other as late as the clocks say, plus 0.2 ms for the filters; changing buttons bends a steady tone up to 2.2 times as sharply at 110 Hz as it is bent anyway, 1.6 at 440 Hz and 2.2 at 2 kHz, the MONO switch no more than it; after 2 s it is silent, and its sweep goes on through the rest. What folds back from loud, high tones is 70 dB below them or lower.

It takes 4.0 to 4.4 % of one core of an M5 Pro for a guitar or a chord, 9.0 to 9.6 % for loud noise, and 0.1 to 0.3 % at rest, at 48 kHz, as the plug-in. The effect by itself takes 7 to 8 % at 192 kHz, and 11 % with noise far too loud.

## Not done

- Nobody has heard it beside a real one, and it hasn't been tried in Logic.
- The chips' hiss and the clocks' leakage are left out, and what the two clocks do to each other.
