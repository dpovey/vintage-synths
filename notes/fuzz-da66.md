# Fuzz-Da66: how it is made

An effect plug-in based on the Dallas Arbiter Fuzz Face, a fuzz pedal of two transistors, and on the Dallas Rangemaster, a treble booster of one. CIRCUIT chooses between three of the first and one of the second. The guitar's coil and volume pot are in the circuit, since these pedals load a guitar so heavily that they sound as they do only together with it. How to use it is in the [manual](../plugins/fuzzda66/README.md).
Diagram: [fuzz-da66-flow.html](fuzz-da66-flow.html); select a box for what the original does and what ours does.

The name: Da for Dallas Arbiter, 66 for the year in which Arbiter [introduced the pedal](https://en.wikipedia.org/wiki/Fuzz_Face).

## Sources

| Source | Gives |
|---|---|
| General Guitar Gadgets' [redraw of the germanium one](https://generalguitargadgets.com/pdf/ggg_ff5_sc_pnp.pdf) | every part's value |
| Fuzz Central's [Fuzz Face](https://fuzzcentral.ssguitar.com/fuzzface.php) and [Rangemaster](https://fuzzcentral.ssguitar.com/rangemaster.php) | drawings of the germanium and the silicon one and of the booster, and which transistors were in them |
| ElectroSmash's [Fuzz Face](https://electrosmash.com/posts/fuzz-face-analysis/) and [Rangemaster](https://electrosmash.com/posts/dallas-rangemaster-analysis/) | the same values, the volts to aim for, the pots' curves |
| R. G. Keen, [The Technology of the Fuzz Face](http://www.geofex.com/Article_Folders/fuzzface/fftech.htm) | gain and leakage of several hundred AC128 transistors that he measured |
| Holmes, Holters and van Walstijn, [Comparison of Germanium Bipolar Junction Transistor Models](https://www.hsu-hh.de/ant/wp-content/uploads/sites/699/2017/10/Holmes-Holters-van-Walstijn-2017-Comparison-of-Germanium-Bipolar-Junction-Transistor-Models-for-Real-time-Circuit-Simulation2.pdf) (DAFx-17): "the paper" | models of measured AC128 and OC44 transistors, and their capacitances |
| The Philips data sheet of the BC107 to BC109 | the silicon one's transistor |

## The circuits

Each is solved part by part, all in one piece: [`face_circuit.rs`](../crates/synth-dsp/src/fx/face_circuit.rs), by [the circuit solver](circuit-solver.md). Their parts are in [`circuits/fuzzda66`](../circuits/fuzzda66).

| The fuzz | Germanium, Unsorted | Silicon |
|---|---|---|
| Into the first base | 2.2 µF | the same |
| First collector to the supply | 33 k | the same |
| Second collector to the supply: to the output, and from there on | 8.2 k, 470 Ω | 8.2 k, 330 Ω |
| Second emitter back to the first base | 100 k | the same |
| FUZZ at the second emitter | 1 k linear, its wiper to ground through 20 µF | the same |
| Output | 10 nF into VOLUME, 500 k audio | the same |

| The booster | |
|---|---|
| Into the base | 5 nF |
| Base to the supply and to ground | 470 k, 68 k |
| Emitter | 3.9 k beside 47 µF |
| Collector | BOOST, a pot of 10 k; its wiper through 10 nF to the output |
| What it feeds | 1 MΩ, as in the paper: an assumption |

The germanium ones and the booster have PNP transistors, with ground at the plus of the battery. Ours turns them over, NPN and +9 V, and turns the sound over again at both ends, which is the same circuit.

| Transistor | Used in | Gain | Leakage, collector to emitter | From |
|---|---|---|---|---|
| AC128 | Germanium | 75 and 120 | 100 µA each | the paper's shape of its curves; gains from ElectroSmash's advice, the leakage that Keen found common |
| AC128 | Unsorted | 45 both | 262 µA | the paper: one that its authors measured |
| BC108C | Silicon | 420 and 480 | next to none | the data sheet: 270 at 10 µA, 520 at 2 mA |
| OC44 | Booster | 108 | 28 µA | the paper: one that its authors measured |

**What makes it sound as it does:** nothing in the fuzz limits the current that the first base takes but what feeds it. It looks like a few kilohms to the guitar, so the coil and the pot decide how much gets in, and how much treble. Turn the guitar's volume down and the pot's own resistance comes in between: the fuzz then goes away long before the sound does. The two transistors rest far from the middle, so one side of the wave clips before the other. The booster leaves the bass out before it amplifies, at its 5 nF.

### Gain and leakage are part of CIRCUIT, not knobs

Real units do vary. Keen measured gains from 16 to about 180, commonly 100 µA of leakage, often 200, and more than 300 in some that he suspects are faulty; and he passes on from people who sold the pedals that only a few in a case of fifty sounded really good. In ngspice both move the same thing, the volts at which the second transistor rests:

| Germanium pair | Second collector rests at |
|---|---|
| **gains 75 and 120, 100 µA: ours** | −6.5 V |
| the same without leakage | −5.7 |
| the same with 200 µA, 300 µA | −7.6, −8.2 |
| gains 40 and 40; 180 and 180; 100 µA | −5.2; −7.6 |
| gains 40 and 40; 50 and 50; next to no leakage | −3.9; −4.6 |
| ElectroSmash's models of an AC128, gains 85 and 120 | −4.4 |
| Unsorted | −7.9 |

No original has a knob for either: whoever built one chose the transistors, or a resistor. So one position has an ordinary pair and one a poor one that was really measured, and there are no knobs that would only move this voltage.

**Our default pair is a leaky one, biased cold.** [ElectroSmash](https://electrosmash.com/posts/fuzz-face-analysis/) aims for −4.5 V, [Fuzz Central](https://fuzzcentral.ssguitar.com/fuzzface.php) for −4.5 to −5, and pairs that leak little get there with the 8.2 k of the drawings. Ours rests 2 V further down, for two reasons: its 100 µA of leakage, and its saturation current of 23.75 µA, which is the paper's, from a specimen that leaks much. That current is a third thing that varies from one transistor to the next. It is heard as a more lopsided wave for soft notes. The second harmonic at 196 Hz, against the first:

| In | Ours, −6.5 V | ElectroSmash's pair, −4.4 V |
|---|---|---|
| 10 mV | −5.9 dB | −19.0 |
| 30 mV | −9.0 | −21.5 |
| 0.1 V | −19.1 | −15.9 |

**Warmth** moves it too, and ours doesn't follow: it stays at 27 °C. With leakage that doubles every 10 °C, the same pair would rest at −6.0 V at 20 °C and at −7.4 at 35.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| FUZZ's capacitor | Fuzz Central and ElectroSmash: 20 µF. General Guitar Gadgets: 22 | 20 µF | 22 is today's standard value for it |
| The silicon one | Fuzz Central: only the 470 Ω becomes 330 | the same | one source |
| The silicon transistor | Fuzz Central lists BC108C, BC183L, BC109, BC109C and BC209C | BC108C | named first; they are close relatives |
| The booster's input | drawings: 5 nF. The paper: 4.7 | 5 nF | the old value, read by two |
| BOOST | 10 k, "sometimes 20" (ElectroSmash) | 10 k | both drawings |
| The booster's transistor | OC44 or OC71 | OC44 | the one that the paper measured |
| The AC128's capacitance | the paper's data-sheet value: 100 pF | 100 pF | with 50, 5 dB more at 8 kHz |

What was left out: the germanium transistors' Early effect, up to 0.4 dB in the fuzz and 1.1 in the silicon one, 2 dB in the booster; and that the charge in a transistor's base follows its current, about 1 dB for harmonics. `scripts/face_circuit.py doubts` has the whole table.

### The guitar

The track is taken as what the guitar gives with nothing in its jack. Ours then puts a guitar before the pedal: 6 k and 2.5 H with 130 pF of its own, then a 250 k audio pot, then a cable of 500 pF: about a Stratocaster's pickup and five metres of cable at 100 pF each. The recording already has what its own guitar, pot and cable do with the knob all the way up. So ours gives the coil back what they draw there: with nothing in the jack, the sound comes out as it went in, within 0.01 dB. Only what the pedal and the knob change is heard.

| | 100 Hz | 300 Hz | 1 kHz |
|---|---|---|---|
| Germanium, FUZZ full, at PICKUP | 37.5 dB | 42.6 | 40.9 |
| at LINE | 54.0 | 51.1 | 49.8 |

**PICKUP is on to begin with, and assumes** that the track is an electric guitar recorded through an input that barely loads it, at 1 V for full scale. For a synth or an amplifier's recording, or behind another pedal, LINE is nearer: the source then has next to no resistance, as a buffer has. There the fuzz is stronger and has more bass. GUITAR works in both.

GUITAR changes the fuzz more than the loudness, as on the real one: 10 mV at 262 Hz have a second harmonic 5.8 dB below the first with it full, 21.7 at half the volts and 27.1 at a fifth. The silicon one is cleaner still, 46.6 dB at half.
Turned down, the pot also stands between the coil and the cable. So the two no longer take the highest treble away together, and a softer sound comes out brighter: with the knob at 50 %, small sounds at 8 kHz come out of Germanium 2 dB below those at 1 kHz, against 23 with it full.

### FUZZ doesn't thump

As drawn, FUZZ's capacitor has no steady volts when its wiper is at ground and 0.3 to 0.6 when it is at the emitter, so turning the knob from end to end at once gives a thump of 0.35 V with the germanium pair, about as loud as the fuzz itself. Ours gives the capacitor's far end the volts that the wiper rests at, so it never has to charge. With the knob still, a clipped tone is within 0.001 mV of the one from the circuit as drawn.

## Decisions

| Question | Choice | Why |
|---|---|---|
| The booster: before the fuzz, or by itself? | by itself, a position of CIRCUIT | players know it as a pedal of its own, into an overdriven amplifier. Two of the plug-in give booster and fuzz, the second at LINE |
| How fine are the steps? | 4 a sample at 44.1 and 48 kHz, 2 at 88.2 and 96, 1 above | [the table below](#cost-and-folding) |
| Mono or stereo? | two circuits with the same knobs | a wide sound stays wide |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions): what a loud pickup gives at its peaks |
| VOLUME and GUITAR | audio pots, an eighth at half | usual ones are at 10 to 15 % there |
| Where does VOLUME start? | 70 % | a compromise: with everything up, pink noise at −18 dB comes out 6 dB softer, and at −38 dB 14 dB louder |
| The booster gives ten times the volts of the fuzz | it comes out 10 dB lower than its circuit has it | so that a guitar's track stays under full scale where VOLUME starts. It is still the louder one. The circuit is as drawn |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

A change of CIRCUIT works as [Fuzz-Eh70's VERSION](fuzz-eh70.md#version).

### Cost and folding

In stereo on an M5 Pro, at half of the blocks, measured while the Mac did other work and before the solver's rounds got cheaper: with 4 steps a guitar now takes about 4 % with the germanium ones, 6 % with Silicon and 2.5 % with the booster, and white noise at most 14 % (F-1033):

| Steps a sample at 48 kHz | Chord, Germanium | Silicon | Booster | White noise, the worst of them | Silence in a song |
|---|---|---|---|---|---|
| 2 | 3 to 4 % of a core | 4 % | 3 % | 9 % | 1 to 2 % |
| **4** | **6 to 7 %** | **7 to 9 %** | **5 to 6 %** | **16 %** | **3 %** |
| 8 | 12 to 13 % | 15 to 16 % | 10 to 11 % | 25 % | 6 to 7 % |

Single blocks take longer: with 4 steps the slowest took 25 % for noise at full scale into Silicon, and 12 % for a chord.

Folding is the loudest tone that isn't in the sound, against the tone itself. With FUZZ all the way up:

| | Steps | 442 Hz | 1.1 kHz | 3.1 kHz | 5 kHz |
|---|---|---|---|---|---|
| Germanium, PICKUP, 0.1 V | 2 | −67 dB | −57 | −47 | −45 |
| | **4** | **−81** | **−71** | **−69** | **−69** |
| | 8 | −95 | −85 | −85 | −94 |
| Germanium, PICKUP, 1 V | **4** | **−70** | **−61** | **−52** | **−48** |
| Germanium, LINE, 1 V | **4** | **−60** | **−48** | **−28** | **−31** |
| Silicon, PICKUP, 0.1 V | 2 | −46 | −38 | −31 | −25 |
| | **4** | **−53** | **−47** | **−38** | **−33** |
| | 8 | −67 | −56 | −51 | −42 |
| Silicon, PICKUP, 1 V | **4** | **−52** | **−44** | **−37** | **−26** |
| Silicon, LINE, 1 V | **4** | **−43** | **−35** | **−26** | **−23** |
| Booster, PICKUP, 1 V | **4** | **−97** | **−82** | **−74** | **−71** |
| Booster, LINE, 1 V | **4** | **−96** | **−67** | **−45** | **−37** |

Four steps are the cheapest that keep the germanium ones clean with a guitar. The silicon one has much steeper edges, since its transistors are fast and nothing in the circuit slows them, so high notes fold back most there, above all at LINE: a bright synth can show it. Eight steps would better that by 6 to 16 dB for nearly twice the cost.

## What was checked

By the tests in `crates/synth-dsp/src/fx/face_tests.rs`, `scripts/face_circuit.py` and the checks in `plugins/fuzzda66/checks.sh`:

- **ngspice,** a simulator that shares no code with ours, from a netlist typed from the drawings with PNP transistors and −9 V. The volts at rest are the same to 1 mV. Small sounds are within 0.05 dB from 30 Hz to 4 kHz and 0.15 at 5 and 8, at 16 settings, with the guitar's knob at 100, 50 and 20 % among them. In 34 tones of 10 mV to 1 V at 262 Hz, 1 and 5 kHz, the first harmonic is within 1 %, and harmonics 2 to 5 are within 0.5 dB or 1 % of the first. The one exception is Silicon at LINE with 5 kHz: 1.2 % off, since its 77th harmonic folds back onto the tone at that rate. At four times the rate it is 0.2 % off.
- **Its transistor isn't quite Ebers and Moll's.** When a junction is reversed by more than about 0.08 V, ngspice replaces the exponential by a cubic, whose slope is larger. Silicon doesn't show that. In a leaky germanium pair it changes the gain for small sounds by up to 0.2 dB. So for small sounds the germanium pairs are compared with their equations, written out for ngspice.
- **The guitar's jack** with nothing in it gives back what came in, within 0.01 dB from 30 Hz to 12 kHz.
- **The pots:** VOLUME at half is 18.1 dB down, and so is GUITAR, where the pedal hardly loads it.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places, but for resistors of 1 GΩ that the solver needs, and ngspice gives both the same gain to 0.01 dB.
- **A change of CIRCUIT** in the middle of a clipped tone, each way between the four: no corner in the wave sharper than the two have by themselves. In silence it makes no sound.
- **Knobs** make no sound by themselves, and don't click when a host moves them in steps of 512 samples.
- **Rates** from 44.1 to 192 kHz: a tone is as loud within 0.1 dB.
- **What could throw it off:** noise ten times over full scale with knobs and CIRCUIT jumping, and input that is no number. Every sample was solved, and it came back to rest.
- **A microvolt** more or less at the input changes a clipped tone by at most 0.25 mV.
- **Tail:** 3 s are reported; it is silent within one.

## Recordings

None of an original was found that may be used and says what went in, so nothing here compares ours with a real one: it agrees with the drawings and with ngspice, and no more is claimed. Looked at on 1 January 2027:

- [EGFxSet](https://egfxset.github.io/) has neither.
- ToneTwist has two copies by Harley Benton, a [Fuzzy Logic](https://zenodo.org/records/10796322) and a [Silly Fuzz](https://zenodo.org/records/10796394), and a [Multidrive Pedal Pro](https://zenodo.org/records/10901450), an emulation. We didn't download them.
- Wikimedia Commons has [four recordings through a copy of a Rangemaster](https://commons.wikimedia.org/wiki/File:Treble_booster_(Rangemaster_clone)_into_clean_amp_with_lots_of_headroom.ogg), without the dry sound.
- It also has at least six recordings through a copy of a silicon Fuzz Face with BC108 transistors (CC BY-SA 4.0), none with its dry sound. In [one of them](https://commons.wikimedia.org/wiki/File:Fuzz_Face_into_clean_Fender_sim.ogg) a guitar is heard without the pedal, then with it, then with the guitar's volume turned down, through a simulated clean amplifier: the nearest to a test of GUITAR, and not used yet.

Nobody has heard ours against a real one or tried it in Logic.
