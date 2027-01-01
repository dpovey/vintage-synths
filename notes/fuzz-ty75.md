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
| The second and third transistor | the maker's drawing: MPS6519. Both redraws: 2N6519 | MPS6519 | a 2N6519 is another, high-voltage type. With gains of 100 in place of 350, full BOOST gives 2 to 7 dB less for small sounds; at 20 % single tones change by up to 2 dB |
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

How far the sound depends on that, in ngspice:

| Instead of ours | BOOST at 20 %, 0.1 V | BOOST full |
|---|---|---|
| 0.3 H | the octave of 330 Hz is 1 dB under the note, where ours is 7.5 over it; 110 Hz is 2 dB softer, 330 Hz 2 and 1 kHz 6 dB louder | from 5 dB softer at 110 Hz to 7 louder at 1 kHz |
| 4 H | that octave is 14 dB over the note; 3 to 5 dB softer | 1 to 7 dB softer |
| turns 1 to 1.725, as a copy's | not tried by itself | 5 dB softer, next to no other change |
| no resistance in the coils | not tried | up to 3 dB |
| 1 % of the field not shared; 300 pF across the coil | not tried | up to 1 dB |

So the inductance is what decides, and it is the guess. Only soft notes don't depend on it: 10 mV at 330 Hz and 1 kHz come out as an octave with any of them.

**No part of the solver is new for it.** Two coils that share all of their field are one coil and a source behind a resistance, and that source, which also draws its share from the first coil, can be written down as resistors, some of them below zero. ngspice has real coupled coils in their place, and both give the same, within 1 %.

### The guitar

The guitar before the pedal is [Fuzz-Da66's](fuzz-da66.md#the-guitar), now in a file of its own, [`guitar.rs`](../crates/synth-dsp/src/fx/guitar.rs), with a tone knob added: an audio pot of 250 k with 22 nF, both usual values, chosen by us. With GUITAR and TONE all the way up it changes nothing that the recording already has, within 0.01 dB.

This pedal's input is some 370 k, so it loads the guitar little. Compared with a source without a coil, small sounds lose 1 dB at 3 kHz and 2.5 to 4 at 4 to 8. So there is no switch between LINE and PICKUP as on Fuzz-Da66. What matters here is how loud the guitar is and how dark, hence the two knobs.

## Decisions

| Question | Choice | Why |
|---|---|---|
| OCTAVE, which disconnects the second diode | added; on to begin with | builders' usual change, in both redraws' pages. It leaves only every other half of the wave, which still has some octave, 10 dB below the note |
| The pedal it was made after | not built | its drawing has other capacitors, a boost pot of 5 k and a second path beside it (5 µF and 4.7 k): a second circuit for a third position. See [below](#for-the-next-one) |
| How fine are the steps? | 4 a sample at 44.1 and 48 kHz, 2 at 88.2 and 96, 1 above | [the table below](#cost-and-folding) |
| Mono or stereo? | two circuits with the same knobs | a wide sound stays wide |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions) |
| The circuit gives up to 3 V and more | it comes out 22 dB lower | so that a loud track stays under full scale where VOLUME starts |
| The steady voltage of a folded wave | taken off, from 7 Hz down | the next unit's input capacitor does that |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

### Cost and folding

Millions of instructions for a second of stereo sound at 48 kHz, the whole plug-in:

| | BOOST 20 % | BOOST full |
|---|---|---|
| A guitar, lead and chords | 760 to 765 | 806 to 810 |
| White noise at full scale | 3,004 | 3,720 |
| The first 3 s of silence | 475 | |
| Silence after that | 20 | |

By the plug-ins with as many instructions in [the table of costs](circuit-solver.md#what-it-costs), a guitar takes some 6 to 8 % of one core of an M5 Pro. Noise at full scale takes some 30 %, over the 10 % that we aim for. Both shares are worked out from the counts, not timed.

Folding is the loudest tone that isn't in the sound, against the louder of the tone and its octave. With BOOST all the way up, which is the worst:

| Steps a sample at 48 kHz | In | 442 Hz | 1.1 kHz | 3.1 kHz | 5 kHz |
|---|---|---|---|---|---|
| 2 | 0.1 V | −48 dB | −43 | −13 | −7 |
| **4** | 0.1 V | **−62** | **−55** | **−28** | **−17** |
| | 1 V | **−60** | **−54** | **−36** | **−29** |
| 8 | 0.1 V | −74 | −67 | −39 | −38 |

Each step finer costs nearly twice as much. The highest fret of a guitar is a little over 1 kHz, so four steps keep its notes clean, and a bright synth above 3 kHz isn't.

### After a loud sound

The first base's large capacitor, 33 µF behind 180 k, takes some 5 s to come back from a loud note, and the next note sounds a little different until then. An effect of ours stops calculating once it is silent, which would hold that up. So this one goes on for 3 s, and after 10 s more it starts from rest.

## What was checked

By the tests in `crates/synth-dsp/src/fx/octave_tests.rs`, `scripts/octave_circuit.py` and the checks in `plugins/fuzzty75/checks.sh`:

- **ngspice,** from a netlist typed from the drawing, with coupled coils for the transformer. Small sounds before the transformer are within 0.05 dB from 30 Hz to 8 kHz at seven settings of the knobs. Fourteen tones of 10 mV to 1 V, from 110 Hz to 5 kHz: the strongest harmonic within 0.6 %, and the first six within 0.5 dB or 0.5 % of the strongest. At 5 kHz that holds at four times the rate that the effect runs at; at its own, what folds back puts harmonics up to 2 dB off.
- **A steady state is none of these:** the tones are compared 0.4 s after they begin, in both, since a loud one goes on moving the circuit for seconds.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places, but for three resistors of 1 GΩ that the solver needs. There the transformer is written as resistors in both; with coupled coils in its place ngspice gives the same within 1 %.
- **The octave:** with BOOST at 0 and a tone of 0.1 V it is 11 dB over the note at 196 Hz and 16 to 21 from 330 Hz to 1.3 kHz. With OCTAVE off it is 11 dB under it.
- **The guitar's jack** with nothing in it gives back what came in, within 0.01 dB from 30 Hz to 12 kHz.
- **Knobs** make no sound by themselves, and don't click when a host moves them in steps of 512 samples.
- **Rates** from 44.1 to 192 kHz: the octave is as loud within 0.1 dB.
- **What could throw it off:** noise ten times over full scale with the knobs jumping. Every sample was solved, and it came back to rest.
- **A microvolt** more or less at the input changes a clipped tone by at most 1.5 mV, of some 3 V.
- **Tail:** 3 s are reported; it is silent within one.

## Recordings

None of an original was found that may be used and says what went in, so nothing here compares ours with a real one: it agrees with the drawing and with ngspice, and no more is claimed. Looked at on 1 January 2027: Wikimedia Commons has fifteen recordings by Skimel, CC BY-SA 4.0, fourteen of them through a copy of the Roger Mayer Octavia, the Firetone by BO Effects, and one that names only a clone; and one recording of another copy, by TheVibratory, CC BY 3.0. [One of them](https://commons.wikimedia.org/wiki/File:Octavia_through_bluesbreaker_sim_(Zoom_G3)_drive_at_0.25.ogg) has the guitar without it and then with it, through a simulated amplifier. None has the dry sound beside it that could be lined up with it. They weren't measured.

Nobody has heard ours against a real one or tried it in Logic.

## For the next one

- **The Foxx Tone Machine,** of [1971](https://www.guitarplayer.com/gear/the-foxx-tone-machine-was-the-fuzz-of-choice-for-peter-frampton-billy-gibbons-and-adrian-belew): the two redraws are there, with a copy's voltages in the [instructions](https://generalguitargadgets.com/pdf/ggg_ftm_instruct.pdf). Four NPN transistors and four germanium diodes, nothing that we lack.
- **The pedal that Tycobrahe traced** is drawn on [WC6W's page](https://qsl.net/wc6w/wc6wvint/fr411.html) with its volts. It would be a second position of a switch.
- **A transformer** is `transformer` in `octave_circuit.rs`. It works for coils that share all of their field and a core that doesn't saturate; an output or a line transformer needs more.
