# Chorus-Bo79: how it is made

An effect plug-in based on the Boss CE-2 Chorus of 1979: one delay chip whose clock follows a triangle, beside the dry sound. How to use it is in the [manual](../plugins/chorusbo79/README.md).
The name: Bo for Boss, 79 for the year. Diagram: [chorus-bo79-flow.html](chorus-bo79-flow.html); select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| the factory's drawing, in [two](https://generalguitargadgets.com/wp-content/uploads/BossCE-2.gif) [scans](https://archive.org/details/boss_CE-2_SCHEMATICS) | the whole circuit with its values; it doesn't name the delay chip and its clock |
| ElectroSmash's [analysis](https://electrosmash.com/posts/boss-ce2-analysis/) with a redraw | the same circuit, with the types: MN3007, MN3101, 4558, TL022 |
| a [forum topic](https://web.archive.org/web/2024/https://www.diystompboxes.com/smfforum/index.php?topic=89044.0) of January 2011 | one real pedal's clock, measured at the delay chip |
| data sheets of the [MN3007](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3007.pdf) and the [TL022](https://www.ti.com/lit/ds/symlink/tl022.pdf) | [the delay chip](bucket-brigade.md); how far the triangle's op-amps go |

**Two readings.** The plug-in's parts lists, [sound](../circuits/chorusbo79/sound.txt) and [sweep](../circuits/chorusbo79/sweep.txt), were typed from the factory's drawing, and the [netlist](../scripts/pedal_chorus_circuit.py) for ngspice from the redraw. They agree in every value that a sound goes through, and differ in three places:

| Part | Factory | Redraw | Ours |
|---|---|---|---|
| The middle that the triangle swings about | its own: R33, R34 and C20 | the sound's | the factory's, in both programs. The pots' currents move it, so the clock [moves a little with DEPTH down](#the-sweep) |
| C26 and C27, in the foot switch's flip-flop | 470 pF, corrected by hand to 220 | 470 pF | left out: they only catch the press |
| Diodes | 1S2473 | 1S1588 | 1S2473; both are small silicon switching diodes |

R31 looks like 18 k in the first scan. It is 10 k in the sharper one and in the redraw.

We found no recording of a real one beside its dry sound. [EGFxSet](https://zenodo.org/records/7044411) has a CE-3, which is another circuit.

## The circuit

[`pedal_chorus.rs`](../crates/synth-dsp/src/pedal_chorus.rs) has the order of things and [`circuits.rs`](../crates/synth-dsp/src/pedal_chorus/circuits.rs) the circuits, the triangle and the clock.

| Part | What it does | Ours |
|---|---|---|
| First amplifier | a transistor, and half a 4558 that lifts the treble, by 14 dB at 5 kHz. This is the dry sound too | the circuit, with the transistor and the amplifier's ends |
| Low-pass | three poles round a transistor | the circuit |
| Delay chip | 1024 stages | [the chip block](bucket-brigade.md) |
| Low-pass | the same again | the circuit |
| Foot switch | a transistor in the chorus's way, which 47 nF open and shut slowly | a resistance that follows the capacitor's volts, [shared](../crates/synth-dsp/src/foot_switch.rs) with [Echo-Bo81](echo-bo81.md) |
| Last amplifier | adds the two and takes the treble back down. There is no knob for the mix | the circuit, with its ends |
| Triangle | RATE and DEPTH; two op-amps | solved for the two capacitors that decide it |
| Clock | an MN3101 that empties 47 pF at each tick, and a resistor that fills them from where the triangle stands | a curve through what ngspice makes of it: it is too fast to be solved here |

Both ways turn the sound over twice, so the chorus adds to the dry sound as it is. The delay chip and what follows run at 80 kHz or more, and what comes before it, with the dry sound, at 160 kHz or more.

## The sweep

| | Ours | A real one |
|---|---|---|
| RATE | 0.32 to 3.6 Hz | 0.3 to 3.5 Hz, second-hand from [Coral Ensemble](https://github.com/dataforte-audio/coral-ensemble) |
| Clock with DEPTH down | 110 kHz, 4.7 ms | about 110 kHz; the gates are fitted to this |
| with DEPTH at noon | 100 to 122 kHz | 100 to 128 kHz; the triangle's height is fitted to this |
| with DEPTH up | 92 to 141 kHz, 3.6 to 5.6 ms | not measured on that pedal |

**Real ones differ.** Two other owners measured 75 to 115 kHz and 113 to 233 kHz with DEPTH up, and the second about 150 with it down; these three numbers are from a search engine's summary of [another topic](https://www.diystompboxes.com/smfforum/index.php?topic=120428.0), which we couldn't open. Nothing in the pedal trims the clock.

**DEPTH down isn't quite still.** The RATE pot's current goes into the middle that the triangle swings about, which 47 µF hold. At the slowest RATE that moves the clock between 108 and 112 kHz. It follows from the factory's drawing; nobody has measured it.

## Assumed

- **The delay chip on 9 V.** The MN3007's sheet is for 14 to 16 V and has no curve over the supply. Ours takes the sound up to 1.9 V: the sheet's 3.3 V at 15, less in proportion to what is left of the supply after one volt, as the MN3205's sheet has it between 5 and 9 V. So how early loud sounds bend is the least certain thing here. That the sheet's loss of treble holds too is assumed.
- **The chip is an MN3007.** ElectroSmash and other descriptions say so; the factory's drawing has only IC3.
- **The MN3101's gates** turn 100 ns late, and pin 7 has 5 pF. Gates twice as slow would make the clock 2 to 5 % slower, and half as slow 1 to 5 % faster; 1 pF makes it 7 to 8 % faster, and 10 pF 7 to 8 % slower. The point at which they turn, 47.5 % of the supply, is fitted to the measured 110 kHz; at a half it would be 102.
- **The triangle's op-amps stop 1 V from either end.** The sheet has 2 V at ±15 V with 10 kΩ on them; here they drive less, and 2 V would give about 103 to 118 kHz with DEPTH at noon.
- **The 4558's stop a volt from either end** of the supply, as in our other pedals.
- **The transistors' gain is 300.** 200 takes 0.1 to 0.3 dB from the chorus, and 400 gives 0.1. The foot switch's transistor is of the class Y; class O would change 0.03 dB.
- **VR3,** the trimmer of the chip's bias, stands where the chip bends least.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Controls | RATE, DEPTH and the foot switch | that is all the original has. RATE shows hertz, which is ours |
| Stereo | both sides are added, and both get the same | the original has one input and one output. [Chorus-Bo85](chorus-bo85.md) and [Chorus-R79](chorus-r79.md) are the stereo ones |
| In silence | the triangle swings on | as in the original, so a note doesn't always begin at the same place. A host's restart begins it anew, so a bounce is the same each time |
| Full scale | 1 V at the input jack | as in the other pedals here |
| Hiss, and the clock in the sound | left out | with hiss it would never rest |

## What was checked

**Against ngspice,** whose delay is a line with the chip's curve. It has none of the chip's own loss of treble, so that was off in ours for this comparison:

| | Ours against ngspice |
|---|---|
| Small sounds at four places, 40 Hz to 6 kHz | within 0.13 dB |
| at 9 kHz, where the chorus is 18 dB below the dry sound | 0.7 dB softer |
| Dry sound and chorus together with the clock standing still, 100 Hz to 3 kHz, where they add and where they cancel | within 1.2 % of the dry sound |
| The chorus from 50 mV to 2 V: level | within 0.05 dB |
| its second and third harmonic, where they are less than 55 dB down | within 1.2 dB |
| Dry sound, 0.1 to 3 V, 40 Hz to 10 kHz: level | within 0.01 dB; 0.1 to 0.3 dB softer once the first amplifier cuts the tops off |
| RATE and DEPTH at six settings: the triangle's rate, and how far DEPTH's wiper goes | within 0.2 %, and within 25 mV |
| The foot switch's 1, 6 and 20 dB, off and on | within 0.3 ms |

One harmonic is further off: a dry tone of 1 V at 2 kHz just reaches the first amplifier's end, which is softer in ours, so its third harmonic is 32 dB down instead of 40.

**The delay, read off a steady tone,** goes up and down by 0.9 ms with DEPTH at noon and 1.9 ms with it up, as often as RATE says.

**Folding back:** how far below a tone at full scale the loudest thing is that doesn't belong to it.

| Tone | 48 kHz | 44.1 kHz |
|---|---|---|
| 3 kHz | 74 dB | 70 dB |
| 5 kHz | 62 dB | 57 dB |
| 10 kHz | 51 dB | 47 dB |

**The foot switch comes on sharply.** Its transistor goes from shut to open within 2 ms, in ngspice too. Under a steady tone of 110 Hz that is a bend 32 times as sharp as the tone's own; from 440 Hz on it hardly shows. Both knobs are silent.

Beside that: noise far too loud stays within 4.5 times full scale at 8 to 384 kHz, no circuit misses a sample, and nothing is left behind; the host's rates agree within 0.1 %; a note after a silence finds the triangle where it would have been, and sounds the same whatever the host's block size; the pedal's volts at rest don't move the sound.

It takes 3.6 % of one core of an M5 Pro for a guitar, 7.7 % for loud noise, and 0.2 % at rest, at 48 kHz, as the plug-in. clap-validator finds nothing wrong.

## Not done

- Nobody has heard it, neither by itself nor beside a real one, and it hasn't been tried in Logic.
- What a battery that runs down does to the clock and the chip.
