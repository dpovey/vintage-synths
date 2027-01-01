# Fuzz-If75: how it is made

An effect plug-in based on the Interfax Harmonic Percolator, a fuzz pedal of one germanium and one silicon transistor. How to use it is in the [manual](../plugins/fuzzif75/README.md).
Diagram: [fuzz-if75-flow.html](fuzz-if75-flow.html); select a box for what the original does and what ours does.

The name: If for Interfax, 75 for "the mid-1970s", which is all that [Aion FX](https://aionfx.com/app/files/docs/particle_documentation.pdf) says of its age. No dated one was found.

## Sources

| Source | Gives |
|---|---|
| madbeanpedals' [Pepper Spray](https://www.madbeanpedals.com/projects/_folders/1590A/pdf/PepperSpray2019.pdf), a copy's document | a drawing with both sets of values, and the volts at rest of a copy of each |
| Aion FX's [Particle](https://aionfx.com/app/files/docs/particle_documentation.pdf), another | both sets, each drawn out. It agrees on every part. Maker, place and age |
| [freestompboxes.org](https://www.freestompboxes.org/viewtopic.php?t=6675&start=180) | an original taken apart: what each part says and what it measures. It is the set called Albini's in the copies' documents. Read in a search engine's extract only, as the forum refuses automated fetches |
| [diystompboxes.com](https://www.diystompboxes.com/smfforum/index.php?topic=133400.0) | that six originals were traced, with different values; the usual set is George Giblet's trace. Read the same way |
| A [layout](http://dirtboxlayouts.blogspot.com/2019/06/interfax-hp-1-harmonic-percolator.html) after Giblet's drawing | where the usual set is told otherwise |
| [Effects Bay](https://www.effectsbay.com/2011/10/harmonic-percolator-fuzzdistortion/) | a builder's words, who took three originals apart: that it passes even harmonics and holds odd ones back |

The maker's own drawing wasn't found, nor volts measured in an original. The two copies' documents are no two witnesses: both go back to the same traces.

## The circuit

It is solved part by part, all in one piece with the guitar: [`percolator_circuit.rs`](../crates/synth-dsp/src/fx/percolator_circuit.rs), by [the circuit solver](circuit-solver.md). Its parts are in [one list](../circuits/fuzzif75/sound.txt), with both sets of values.

| Part | MEASURED | USUAL |
|---|---|---|
| HARMONICS, an audio pot, and 100 pF from its wiper to ground | 100 k | the same |
| Into the first base | 50 nF | the same |
| First transistor, 2N404A, PNP germanium: collector to base | 51 k | 220 k |
| its collector to ground | 91 k beside 1.5 nF | 20 k beside 1 nF |
| Both emitters, joined, to ground | 47 µF | the same |
| From the first collector to the second base | 2.2 µF | 1 µF |
| Second transistor, 2N3565, NPN silicon: collector to base | 3.9 M | 750 k |
| its collector to 9 V | 91 k | the same |
| To the diodes | 100 nF | the same |
| The diodes, 1N695, germanium: one straight to ground, the other by 4.7 k | | the same |
| BALANCE, an audio pot | 50 k | the same |

**What makes it unlike other fuzzes:** the emitters of the two transistors meet, and nothing else is there but a capacitor. So one current runs from the supply through both, and each sets the other's.

**The guitar** is [Fuzz-Da66's](fuzz-da66.md#the-guitar). Its coil matters much: with HARMONICS all the way up, PICKUP is 14 dB below LINE at 1 kHz for small sounds, and 35 at 3 kHz.

### Where the usual set is told otherwise

In ngspice, against the values above:

| Question | Ours | Otherwise |
|---|---|---|
| Between the transistors | 1 µF | 0.1 µF in the layout: small sounds lose 14 dB at 30 Hz and 3 at 100 Hz |
| First collector to ground | 20 k | 22 k in the layout: 0.2 dB. 91 k, as in the other set: 1.5 dB softer |
| Into the first base | 50 nF, as madbeanpedals' page 8 says: "C2 is 50n in all versions" | 47 nF in the drawings of both copies, its own too: the nearest value that is made today |
| Capacitor beside it | 1 nF | none in the layout: 0.1 dB |

## The transistors

Both types say little: an original's measured 47 and 263 on a hand tester. They were fitted to the ten volts of the two copies, one pair for both, at 9.23 V, which is what a diode in the supply leaves of 9.42, and with the 10 MΩ of a usual meter, which pulls at the bases. The supply's diode and the meter are assumptions. The meter explains why the second base reads lower than its emitter.

| Volts at rest | 1st collector | 1st base | Emitters | 2nd collector | 2nd base |
|---|---|---|---|---|---|
| MEASURED, told | 3.70 | 3.77 | 3.90 | 5.41 | 3.80 |
| fitted | 3.73 | 3.79 | 3.89 | 5.45 | 3.80 |
| USUAL, told | 1.37 | 1.89 | 2.01 | 2.91 | 2.58 |
| fitted | 1.38 | 1.88 | 2.02 | 2.92 | 2.56 |

That gives gains of 26 and 161, a saturation current of 1.1 µA and a leak of 0.16 µA.

**Only the second gain, about 161, is firm.** The volts don't settle the first transistor: every gain from 6 to 30 fits all ten within 0.05 V, each with its own leak. Gains of 35 and up don't fit. `scripts/percolator_circuit.py held` works this out from its own solution of the circuit at rest, without ngspice. The last two columns are ngspice's, at 330 Hz:

| First gain | Leak, µA | Worst of ten, V | Small sounds at MEASURED, against ours | Even harmonics lead at MEASURED from |
|---|---|---|---|---|
| 6 | 7.5 | 0.05 | 16 to 17 dB softer | 0.2 to 0.3 V |
| 8 | 5.3 | 0.05 | 12 to 13 dB softer | 0.1 to 0.2 V |
| 10 | 3.9 | 0.04 | 9 to 10 dB softer | 50 mV to 0.1 V |
| 15 | 1.9 | 0.04 | 4 to 5 dB softer | 20 to 30 mV |
| 20 | 0.9 | 0.04 | 1 to 2 dB softer | 3 to 10 mV |
| 26, near ours | 0.14 | 0.04 | the same | 3 to 10 mV |
| 30 | 0.01 | 0.05 | 0.3 dB louder | 3 to 10 mV |
| 35 | 0.002 | 0.11 | doesn't fit | |

At USUAL the even ones lead from 3 to 10 mV up with every one of them.

**Its data sheet rules out the two lowest,** and no more. The [2N404's](https://cdn.shopify.com/s/files/1/0268/7746/0673/files/2N404_Datasheet.pdf) leaks 5 µA at most, at 12 V and 25 °C. The gain it promises is 30 at 12 mA, but the pedal runs it at about 0.04 mA, where a transistor amplifies less and the sheet says nothing. We took the 2N404A to be the same but for the volts it bears; its own sheet wasn't read.

A hand tester reads a germanium transistor higher, as its leak counts too, so 47 and 26 don't contradict each other. The volts of a third copy fit no pair better than 0.08 V, and its supply isn't told.

What another pair would change, in ngspice:

| Instead of ours | Small sounds | Loud ones |
|---|---|---|
| Gains of 47 and 263 | 0.5 dB louder at MEASURED, 2 to 4 at USUAL | little |
| A leak of 0.05 or 0.5 µA | 1 dB at most | little |
| A leak of 2 µA and our gain, which misses the volts by 0.33 V | 8 to 9 dB softer at MEASURED, next to nothing at USUAL | at MEASURED odd harmonics lead up to 0.1 V |
| A first gain of 15 | 4 dB softer at USUAL | little |
| Diodes that conduct ten times as much | 7 to 10 dB softer | 3 dB softer |
| 7.5 V from a flat battery | 2 dB softer | little |
| Four times the capacitance, or an Early voltage of 50 V | 0.8 dB at most, at 8 kHz | nothing |

So a pedal with a leaky first transistor is another pedal, at MEASURED most of all. Aion FX's document says otherwise: that the circuit is "pretty tolerant of leakage", up to 150 to 300 µA. That may be about whether it works; here it is about how it sounds.

## Are they even harmonics?

It is known for even harmonics, and for holding odd ones back. Here are all even and all odd ones above the note, to the 15th, in dB against the note: 330 Hz through the pickup, HARMONICS all the way up.

| In | MEASURED, even | odd | USUAL, even | odd |
|---|---|---|---|---|
| 1 mV | −36 | −20 | −29 | −16 |
| 3 mV | −22 | −16 | −17 | −16 |
| 10 mV | −11 | −17 | −6 | −17 |
| 30 mV | −6 | −17 | −2 | −7 |
| 0.1 V | −8 | −14 | −4 | −11 |
| 1 V | −6 | −12 | −3 | −9 |

- **Even ones lead from about 10 mV up,** the octave first of all. At MEASURED that depends on the first transistor: with the leakiest that its data sheet allows it is 50 mV to 0.1 V (see [the transistors](#the-transistors)). At 110 Hz and 1 V at MEASURED the two are alike.
- **Odd ones lead in softer notes, and are never held back:** they stay 7 to 20 dB under the note.
- **It is the transistors, not the lopsided diodes.** Without the diodes the even ones lead just as they do with them, and with both diodes straight to ground there are slightly more.

This rests on the transistors above. The circuit alone decides it, and no real pedal was measured.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Which values? | both sets, on a switch, MEASURED first | the one is the only original found with every part read; the other is what most copies have. The panel names no player |
| DIODES | added, on is the original | many copies have that switch |
| Loudness | 6 dB louder than the circuit, and 12 dB softer without the diodes | the diodes leave 0.3 V; without them it gives about 2 |
| How does DIODES switch? | the pedal with them and the one without cross over, as the two sets do | a contact that moves from open to shut, with the loudness beside it, gave bursts of up to 11 dB, and up to 5 when the two were tied together |
| LINE | as loud as its circuit gives it | its peaks are held by the diodes |
| The one with two silicon transistors | not built | the same circuit with other transistors; no values measured in an original were found |
| How fine are the steps? | 4 a sample at 44.1 and 48 kHz, 2 at 88.2 and 96, 1 above | [the table below](#cost-and-folding) |
| Mono or stereo? | two circuits with the same knobs | a wide sound stays wide |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions) |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

The crossfade between the two sets is Fuzz-Ty75's, now in [`switched.rs`](../crates/synth-dsp/src/fx/switched.rs) for both.

### Cost and folding

Share of one core of an M5 Pro, the mean of two seconds in stereo:

| | 48 kHz | 96 kHz | 192 kHz |
|---|---|---|---|
| A guitar, MEASURED | 4.6 % | 4.7 | 8.4 |
| A guitar, USUAL | 4.8 | 4.9 | 8.6 |
| White noise at full scale, MEASURED | 12.4 | 11.7 | 20.2 |
| White noise at full scale, USUAL | 10.0 | 11.8 | 21.0 |

After a loud note the second base's capacitor comes back through 3.9 M, so what comes out falls by a third each second at MEASURED, far below hearing. The plug-in goes on working until that is under a millionth of full scale: 11 to 20 s, and 5 to 7 at USUAL.

Folding is the loudest tone that isn't in the sound, against the louder of the tone and its octave. At LINE, which is the worst, at MEASURED:

| Steps a sample at 48 kHz | In | 442 Hz | 1.1 kHz | 3.1 kHz | 5 kHz |
|---|---|---|---|---|---|
| 2 | 0.1 V | −94 dB | −48 | −27 | −23 |
| | 1 V | −49 | −28 | −16 | −11 |
| **4** | 0.1 V | **−97** | **−60** | **−41** | **−33** |
| | 1 V | **−70** | **−43** | **−25** | **−24** |
| 8 | 0.1 V | −97 | −83 | −50 | −43 |
| | 1 V | −80 | −55 | −35 | −24 |

USUAL is up to 6 dB worse, and so is either at 44.1 kHz. A guitar has little up there, so 4 steps were kept.

## What was checked

By the tests in `crates/synth-dsp/src/fx/percolator_tests.rs`, `scripts/percolator_circuit.py` and the checks in `plugins/fuzzif75/checks.sh`:

- **ngspice,** from a netlist typed from the drawings. Small sounds are within 0.1 dB from 30 Hz to 8 kHz at eight settings. Twenty tones of 3 mV to 0.3 V, from 110 Hz to 5 kHz: the strongest harmonic within 0.4 %, and the first six within 0.7 % of the strongest.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places, but for resistors of 1 GΩ and the diodes' contact, and the same gain within 0.01 dB.
- **Knobs and the switch between the sets** make no sound by themselves, and don't click when a host moves them in steps of 512 samples.
- **DIODES in the middle of a note:** the peak on the way is at most 0.6 dB over the louder end, at 110 Hz to 1 kHz in both sets. PICKUP makes up to 2.3 dB at 1 kHz, which is the circuit's: nothing is turned up or down with it.
- **Rates** from 44.1 to 192 kHz: a tone is as loud. It runs at 8 to 384 kHz.
- **What could throw it off:** noise ten times over full scale with the knobs jumping. Every sample was solved, and it came back to rest.
- **A microvolt** more or less at the input isn't heard.
- **Tail:** 6 s is reported. What is left then is below −80 dB after a sound up to full scale, and −69 after a 440 Hz tone of more than that.
- **Louder than full scale,** at MEASURED: from about 1.4 times on, a tone can leave it silent and then bring a thump of −15 to −18 dB, about half a second to 8 s later. The louder the tone, the later. ngspice does the same, as the second base comes back through 3.9 M for seconds. So it was left in.

## Recordings

None of an original was found that has its dry sound too, so nothing here compares ours with a real one. Looked on 2 January 2027, by web search.

Nobody has heard ours or tried it in Logic.
