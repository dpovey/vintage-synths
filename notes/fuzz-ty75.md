# Fuzz-Ty75: how it is made

An effect plug-in based on the Tycobrahe Octavia, a fuzz pedal that folds the wave over, so that it sounds an octave up. How to use it is in the [manual](../plugins/fuzzty75/README.md).
Diagram: [fuzz-ty75-flow.html](fuzz-ty75-flow.html); select a box for what the original does and what ours does.

The name: Ty for Tycobrahe, 75 for the year that [the pedal shown by Google Arts & Culture](https://artsandculture.google.com/asset/tycobrahe-octavia-octave-effect-pedal-tycobrahe-sound-company/eAF8uc06YC105g) is dated. A dealer dates [another one](https://vintageandrare.com/showroom/product/Tycobrahe-Octavia-1976-2158) 1976 and has them made "in the mid 1970's". No advertisement or price list was found that gives the first year.

## Sources

| Source | Gives |
|---|---|
| WC6W's [page on the Octavia](https://qsl.net/wc6w/wc6wvint/fr411.html): "the maker's drawing" | Tycobrahe's own drawing, by hand, with four voltages; and the drawing that it was made after, traced from an older pedal that came to Tycobrahe for repair |
| Fuzz Central's [Octavia](https://fuzzcentral.ssguitar.com/octavia.php) | a redraw, and the change that switches the octave off |
| General Guitar Gadgets' [redraw](https://generalguitargadgets.com/pdf/ggg_toct_sc.pdf) and [instructions](https://generalguitargadgets.com/pdf/ggg_toct_instruct.pdf) | a second redraw; how to set it for the octave; volts of a copy |
| Xicon's [data sheet of the 42TM series](https://static.chipdip.ru/lib/561/DOC012561984.pdf) | the transformer that copies use |
| Data sheets of the [MPS6519](https://static.chipdip.ru/lib/803/DOC030803381.pdf) and the [MPSA18](https://my.centralsemi.com/datasheets/MPSA18.PDF) | gain and capacitance of the transistors |

**Why this one and not the Foxx Tone Machine,** the other candidate: of the Tone Machine only redraws were found ([General Guitar Gadgets](https://generalguitargadgets.com/pdf/ggg_ftm_sc.pdf), [Fuzz Central](https://fuzzcentral.ssguitar.com/foxx.php)), and no recording of either that could decide. They share only the idea. The Tone Machine has no transformer: one transistor gives the sound twice from its collector and emitter, and two more stages come after the diodes. So they aren't one plug-in with a switch. [What it needs](#for-the-next-one) is below.

## The circuit

It is solved part by part, all in one piece with the guitar: [`octave_circuit.rs`](../crates/synth-dsp/src/fx/octave_circuit.rs), by [the circuit solver](circuit-solver.md). Ground is at the battery's plus, and the supply is −9 V.

| Part | Value |
|---|---|
| Into the first base | 0.1 µF; 150 pF from there to ground |
| First base's volts | 680 k to ground; 820 k and 180 k to the supply, with 33 µF between the two |
| First transistor, MPSA18 | collector 220 k to ground, beside it 220 Ω and 1 nF; emitter 1 k to the feedback |
| Second, MPS6519, a follower | emitter 22 k to ground |
| Third, MPS6519 | emitter 470 Ω beside 220 µF; collector 1.2 k to the supply |
| Feedback | 47 k from the third collector; from there 100 µF and BOOST, 1 k, to ground |
| To the transformer | 33 µF |
| After it | a germanium diode at either end, both into VOLUME, 500 k audio; the middle is at ground |

**What makes it sound as it does:** the transformer gives the sound twice, once upside down, and the diodes let through whichever is above zero. A wave folded over like that repeats twice as often: an octave up. But a wave that the transistors have already squared off has nothing left to fold: both halves come out the same and make a steady voltage. What is left is their edges and how unequal the halves are. So the octave is there for soft playing and a low BOOST, and goes under in a loud fuzz:

| The octave against the note, BOOST half way | 196 Hz | 330 Hz | 660 Hz | 1,047 Hz |
|---|---|---|---|---|
| a soft note, 30 mV | +3.7 dB | +8.0 | +6.8 | +4.0 |
| with the guitar's tone at 0 | +3.4 | +6.2 | +5.8 | +10.9 |
| a loud note, 0.3 V | −34.8 | −13.9 | −8.2 | −6.9 |
| with the guitar's tone at 0 | −26.4 | −12.9 | −4.9 | −5.8 |

From ngspice, 0.4 s into a plain sine. So for these sines the tone knob helps high notes only. General Guitar Gadgets' instructions say the same of loudness: turn the input and the boost down for the octave, as with both full it is lost. That is why BOOST starts at 20 %.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| The second and third transistor | the maker's drawing: MPS6519. Both redraws: 2N6519 | MPS6519 | a 2N6519 is another, high-voltage type. With gains of 100 in place of 350, full BOOST gives 2 to 7 dB less for small sounds; 20 % hardly changes (the table below) |
| The diodes | the maker's drawing: 1N270. The redraws: 1N34A | germanium, one model for both | silicon ones would change no harmonic by more than 0.5 dB here |
| The boost pot | the maker's drawing: 1 k, reverse audio. The redraws: 1 k linear | reverse audio | it is the maker's |
| The first base's volts | the maker's drawing: −4.1. Its resistors: −3.6 | the resistors | the other three voltages fit them: −2.8, −2.2, −1.6, ours −2.90, −2.32, −1.65 |

General Guitar Gadgets measured a copy at 9.4 V. ngspice, at that supply, has the third transistor's emitter and collector at 1.73 and 4.97 V from ground, and the copy 1.7 and 5.0.

### The transformer

What it was isn't printed anywhere that we found. The maker's drawing has two numbers beside it, which we read as 180 Ω and 1.6 k; the scan is coarse. Whether they are the coils' resistance or their impedance, both give the same number of turns, about 1 to 3, since either grows with the square of the turns in coils of one size. So ours has:

| | Ours | From |
|---|---|---|
| Turns | 1 to 3 in all, 1 to 1.5 for each half | the two numbers |
| Resistance | 180 Ω and 1.6 k | the two numbers, taken as what a meter shows |
| Inductance | 1 H on the transistor's side | **a guess.** In Xicon's table a 2 k coil has 155 Ω; a maker who promises −3 dB at 300 Hz for such a coil needs half a henry at least |
| Field that the coils don't share, capacitance, a core that saturates | none | no data |

How far the sound depends on that, for tones from 110 Hz to 1 kHz, in ngspice. Small sounds are before the transformer, at 100 Hz:

| Instead | BOOST full | Small sounds |
|---|---|---|
| 0.3 H | the balance changes much: the third harmonic of 330 Hz at 0.1 V is 4 dB higher, and 1.2 to 5 dB louder in all | −4 dB |
| 4 H | as much the other way; up to 7 dB softer | +2.5 dB |
| turns 1 to 1.725, as a copy's | 5 dB softer, next to no other change | the same |
| no resistance in the coils | up to 3 dB | +0.4 dB |
| 1 % of the field not shared, 300 pF across the coil | up to 1 dB | the same |
LOWROWS
**No part of the solver is new for it.** Two coils that share all of their field are one coil and a source behind a resistance, and that source, which also draws its share from the first coil, can be written down as resistors, some of them below zero. ngspice has real coupled coils in their place, and both give the same, within 1 %.

### The guitar

The guitar before the pedal is [Fuzz-Da66's](fuzz-da66.md#the-guitar), now in a file of its own, [`guitar.rs`](../crates/synth-dsp/src/fx/guitar.rs), with a tone knob added: an audio pot of 250 k with 22 nF, both usual values, chosen by us. With GUITAR and TONE all the way up it changes nothing that the recording already has, within 0.01 dB.

This pedal's input is some 370 k, so it loads the guitar little. Compared with a source without a coil, small sounds lose 1 dB at 3 kHz and 2.5 to 4 at 4 to 8. So there is no switch between LINE and PICKUP as on Fuzz-Da66. What matters here is how loud the guitar is and how dark, hence the two knobs.

## Decisions

| Question | Choice | Why |
|---|---|---|
| OCTAVE, which disconnects the second diode | added; on to begin with | builders' usual change, in both redraws' pages. It leaves only every other half of the wave, which still has some octave, 10 dB below the note |
| The pedal it was made after | not built | its drawing has other capacitors, a boost pot of 5 k and a second path beside it (5 µF and 4.7 k): a second circuit for a third position. See [For Dean](#for-the-next-one) |
| How fine are the steps? | 4 a sample at 44.1 and 48 kHz, 2 at 88.2 and 96, 1 above | [the table below](#cost-and-folding) |
| Mono or stereo? | two circuits with the same knobs | a wide sound stays wide |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions) |
| The circuit gives up to 3 V and more | it comes out 20 dB lower | so that a loud track stays under full scale where VOLUME starts |
| The steady voltage of a folded wave | taken off, from 7 Hz down | the next unit's input capacitor does that |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |
