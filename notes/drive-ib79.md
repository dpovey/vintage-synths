# Drive-Ib79: how it is made

An effect plug-in based on the Ibanez Tube Screamer: a follower, a chip that amplifies with two diodes round it, a tone control, and a follower again. VERSION chooses between the TS808, the TS9 and the Boss SD-1, which is the same circuit with other values and a third diode. How to use it is in the [manual](../plugins/driveib79/README.md).
Diagram: [drive-ib79-flow.html](drive-ib79-flow.html); select a box for what the original does and what ours does.

The name: Ib for Ibanez, 79 for the year. [Analog Man's history](https://www.analogman.com/tshist.htm) has a first TS-808 of 1979 in a narrower case, with two other chips; the usual ones that it dates are of 1980 and 1981. [Wikipedia](https://en.wikipedia.org/wiki/Ibanez_Tube_Screamer) has 1979 too. Ours is the usual one. The TS9 followed in 1982, the SD-1 in 1981.

## Sources

| Source | Gives |
|---|---|
| [kanengomibako's trace](https://kanengomibako.github.io/pages/00336.html) of a TS9 made in Japan in 2023: "the trace" | every part's value from a real one, some measured |
| [R. G. Keen's "Technology of the Tube Screamer"](http://www.geofex.com/Article_Folders/TStech/tsxtech.htm): "Keen" | a drawing, and what differs between the TS808, TS9, TS5 and TS10 |
| General Guitar Gadgets' [redraw](https://generalguitargadgets.com/pdf/ggg_its8_sc.pdf) and [modifications](https://generalguitargadgets.com/pdf/ggg_its8_mods.pdf): "GGG" | every value of the TS808; the changes that make a TS9, a TS10 or an SD-1 of it; volts measured on a build |
| [ElectroSmash's analysis](https://electrosmash.com/posts/tube-screamer-analysis/) | every value of the TS808 |
| [Aion FX's Stratus](https://aionfx.com/app/files/docs/stratus_documentation.pdf), a clone's document | the TS808's and TS9's values |
| El Griton's layout of 2004 for a TS808, TS9 and SD-1 ([forum](https://www.hobbielektronika.hu/forum/getfile.php?id=180212)) | the same |
| [Boss's own diagram of the SD-1](https://www.hobby-hour.com/electronics/s/sd1-super-overdrive.php) | every value of the SD-1 |
| [Ibanez's own diagram of the TS-808](https://electricdruid.net/images/overdrive/IbanezTS-808Tubescreamer.jpg), MP-D01201A, linked from [Electric Druid's article](https://electricdruid.net/?p=66938) | every value of the TS808, and the letters of its pots |
| [barbarach's comparison](https://barbarach.com/tube-screamer-like-pedals/) of Tube Screamer relatives | the SD-1's values again |
| [NJM4558's data sheet](https://www.nisshinbo-microdevices.co.jp/en/pdf/datasheet/NJM4558_E.pdf) | the chip: 3 MHz, 1 V/µs, 100 dB, 25 nA, and a simplified circuit of its inside |
| [EGFxSet](https://egfxset.github.io/) (CC BY 4.0) | guitar notes, dry and through a Tube Screamer Mini |

## The circuit

The whole sound path is solved part by part: [`overdrive_circuit.rs`](../crates/synth-dsp/src/fx/overdrive_circuit.rs), by [the circuit solver](circuit-solver.md). The parts are in [`circuits/driveib79`](../circuits/driveib79), one list for the two Ibanez and one for the SD-1. All three versions are one list of sums with other values. The numbers are the trace's; the SD-1 has its own on Boss's diagram.

| Part | TS808 | TS9 | SD-1 |
|---|---|---|---|
| **First follower:** into it (C1, R1) | 22 nF, 1 k | the same | 47 nF, 10 k |
| base to half the supply (R2); emitter to ground (R3) | 510 k; 10 k | the same | 470 k; 10 k |
| **Clipper:** into the chip (C2), and there to half the supply (R5) | 1 µF, 10 k | the same | 18 nF, 100 k |
| its other input to half the supply (R4, C3) | 4.7 k, 47 nF | the same | 4.7 k, 47 nF |
| feedback: fixed (R6), DRIVE | 51 k, 500 k audio | the same | 33 k, 1 M linear |
| beside it (C4) | 51 pF | the same | nothing |
| diodes, one way and the other | 1 and 1 | the same | 1 and 2 in a row |
| **Tone:** low-pass (R7, C5) | 1 k, 0.22 µF to ground | the same | 10 k, 18 nF to half the supply |
| to half the supply (R9) | 10 k | the same | nothing |
| TONE; its wiper to ground (C6, R8) | 20 k; 0.22 µF, 220 Ω | the same | 20 k; 27 nF, 470 Ω |
| the second chip's feedback (R10) | 1 k | the same | 10 k with 10 nF beside it |
| **Output:** (C7, R11), LEVEL | 1 µF, 1 k, 100 k linear | the same | 1 µF, 4.7 k, 10 k linear |
| wiper to half the supply (R17) | 510 k | the same | nothing |
| into the second follower: the switch or resistor, C8, R12 | 100 Ω, 0.1 µF, 510 k | the same | 22 k, 47 nF, 1 M |
| its emitter to ground (R13) | 10 k | the same | 10 k |
| **out of it (R14, C9, R15)** | **100 Ω, 10 µF, 10 k** | **470 Ω, 10 µF, 100 k** | 1 k, 1 µF, 100 k |
| **Half the supply:** two resistors, and a capacitor | 10 k each, 47 µF | the same | 33 k each, 47 µF |
| Most that it amplifies a small sound: DRIVE at 0, half, full; TONE at half | 15, 22, 34 dB | 15, 22, 34 dB | 9, 32, 37 dB |

The last row is ngspice's. The transistors are 2SC1815 with a gain of 300, the diodes 1N914 by their usual model, and the chip a 4558. Each diode has 4 pF of its own, as the usual model says: beside the clipper's 51 pF that is 59, and in the SD-1, where two in a row have half, 6 pF by themselves.

**What makes it sound as it does:** the diodes only stop the chip from amplifying further, so its output is the clipped sound plus the sound that came in. What comes in is never cut off, and an attack stays an attack. The 47 nF at the chip's other input lets it amplify less below 720 Hz, so the bass is hardly clipped, and the low-pass behind it takes the treble back. That is the hump at about 800 Hz.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| R14 and R15, the only difference between TS808 and TS9 | Keen, GGG, Aion, El Griton: 100 Ω and 10 k in the TS808, 470 Ω and 100 k in the TS9. The trace has the TS9's | the same | all agree. The TS9 is 0.1 dB louder; their odd harmonics are the same |
| C1 | trace, GGG: 22 nF. Ibanez's diagram, Keen, ElectroSmash: 20. El Griton: 27 | 22 nF | read from a real one, though a TS9; 20 is 0.24 dB less at 30 Hz |
| C4 | Ibanez's diagram, GGG, Keen, ElectroSmash: 51 pF. The trace couldn't read it, and measured 49. Aion: 47 | 51 pF | 47 is 0.2 dB more at 8 kHz |
| C9 | Aion: 1 µF. The others: 10 | 10 µF | Aion is alone; 1.1 dB at 30 Hz in the TS808 |
| DRIVE's curve | Ibanez's diagram, trace, GGG, ElectroSmash, El Griton: audio. Aion: the original's was linear | audio | its maker's. It decides what half means, not what full is |
| LEVEL's curve | Ibanez's diagram, trace, Keen's drawing, ElectroSmash's list, El Griton: linear. GGG, Aion, and the text of Keen's and ElectroSmash's pages: audio | linear | its maker's, and read from a real one |
| LEVEL's cold end, and C3's | ElectroSmash: ground. Ibanez's diagram, the trace: half the supply | half the supply | its maker's |
| **TONE's curve** | the trace: W; Ibanez's diagram, Keen, ElectroSmash: G. [One builder](https://manticorefx.wordpress.com/2015/01/14/more-tube-screamer-stuff/) calls them the same. A forum has 10, 50 and 90 % at 30, 50 and 70 % of the way, slow at the ends. ElectroSmash's picture of it is steeper there still | two audio tapers back to back: 11 % at 30 % | nobody's measurement of one was found. The ends and the middle are certain |
| The diodes | Ibanez's diagram: MA150. Trace: 1N4148. GGG: 1N914. ElectroSmash: MA150 | 1N914 | no model of an MA150 was found; with another published model of such a diode, levels change by at most 0.15 dB, and 0.33 in the SD-1 |
| The TS10 | GGG and Keen: the TS9's output resistors, and 220 Ω at the first transistor. Elsewhere Keen has 1 k there | not built | 220 Ω more there change nothing at all |
| The narrow TS808 of 1979 | the builder above: chips in place of the followers | the usual one | no trace of it was found |
| The SD-1's LEVEL | Boss and GGG: 10 k. barbarach: 100 k | 10 k | its maker's |
| The SD-1's DRIVE | Boss, GGG, and the trace's page: 1 M linear | the same | all agree |

What isn't known changes little: transistors with half the gain take 0.8 dB at 30 Hz and 0.15 dB above, and one chip's input current isn't another's. With 80 nA in place of 25, the TS808's even harmonics go from 47 to 37 dB below the sound. GGG measured 3.0 and 2.5 V at the first transistor, where ours has 4.0 and 3.3; a transistor with a gain near 100 would explain that. `scripts/overdrive_circuit.py doubts` has the whole table.

### The chip

Which of its limits can be heard was decided by measuring. `scripts/overdrive_circuit.py` has a 4558 of 14 transistors, after the data sheet's simplified circuit; on ±15 V it reaches the data sheet's speed (3.1 MHz, 1.05 V/µs). In the pedal, with DRIVE and TONE full, simpler chips differ from it by:

| Chip | A small sound at 8 kHz, TS808 and SD-1 | Harmonics of tones up to 1 V |
|---|---|---|
| **3 MHz, gain, input current: ours** | **−0.01, −0.10 dB** | **0.11 dB** |
| the same with slew rate and stops | +0.02, −0.12 | 0.11 |
| the same with a quarter of the slew rate | −0.01, −0.10 | 0.15 |
| without the input current | 0.00, +0.06 | the TS808's even ones 15 dB off |
| a quarter as fast | −2.8, −6.2 | 0.15 |
| perfect | +1.06, +1.47 | 0.11 |

- **Its speed is heard,** in the treble with DRIVE up. So ours has it, as one pole.
- **Its slew rate isn't:** the diodes hold the output to about half a volt beyond the input, so it never has to move fast.
- **Its input current** shifts the diodes by a few millivolts. In the TS808, whose halves are otherwise equal, that is where the even harmonics come from, 42 dB below the sound.
- **Its stops** are reached only by input above 2 V. Up to there ours is within 0.03 dB of the transistors; at 3 V the TS808 still is, and the SD-1 is 1 dB off. The plug-in lets 4 V in.
- **The second chip** only has to follow half a volt. It is perfect in ours.

### Four pieces

A chip's output doesn't feel what hangs on it, so the circuit falls into four that are solved in turn: follower, clipper, tone, output. Each has few parts that bend. Against the same circuit solved in one piece, 0.6 V of tone with noise on it comes out within 0.2 mV.

### Half the supply gives

All four pieces end at half the supply, which is two resistors and 47 µF. The clipped sound that flows into it through the tone stage and LEVEL moves it a little, and that gets back to the chip's inputs. With DRIVE full it makes soft sounds up to 0.46 dB quieter around 100 Hz in the TS808, and 0.63 dB at 300 Hz in the SD-1, whose tone capacitor ends there too. Loud sounds change by less than 0.1 dB.
So ours has it: after each step, what flowed through those resistors moves one voltage, which all four pieces see in the next step. It costs a few sums.

### DRIVE doesn't thump

The chip's input current goes through DRIVE, so the clipper's output rests up to 12 mV elsewhere at each place of the knob, 23 in the SD-1. Turned at once, that is a click. Ours calculates where the output rests and takes that away before the tone stage. All that follows is linear up to the capacitor that blocks steady volts, so nothing else changes.

### VERSION

All three circuits are made beforehand, so a change asks for no memory. The new one starts from rest and plays along unheard for 60 ms, then the two cross over in 30. Only then do both take processor time. One that is asked for meanwhile has to wait until that is done. While nothing plays, it changes at once.

## Decisions

| Question | Choice | Why |
|---|---|---|
| The SD-1 as a version, or a plug-in? | a version | the same circuit with other values |
| Its label | Uneven | no maker's names on the panel; it says what is different |
| How fine are the steps? | 4 a sample at 44.1 and 48 kHz, 2 at 88.2 and 96, 1 above | [the table below](#cost-and-folding) |
| Mono or stereo? | two circuits with the same knobs | a wide sound stays wide |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions): what a loud pickup gives at its peaks |
| Where does LEVEL start? | 85 % | pink noise at −18 dB then comes out as loud, within 0.2 dB, with DRIVE at half |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

### Cost and folding

In stereo on an M5 Pro, measured while the Mac did other work and before the solver's rounds got cheaper: with 4 steps a guitar now takes about 6 % and white noise 14 % (F-1033). Folding is the loudest tone that isn't in the sound, against the tone that went in, with DRIVE and TONE all the way up, the worse of 0.1 and 1 V:

| Steps a sample at 48 kHz | A chord | White noise at full scale | 442 Hz, TS808 and SD-1 | 1.1 kHz | 3.1 kHz | 5 kHz |
|---|---|---|---|---|---|---|
| 2 | 5 to 6 % of a core | 8 to 9 % | −80, −76 dB | −58, −54 | −41, −37 | −33, −26 |
| **4** | **8 to 10 %** | **12 to 16 %** | **−96, −91** | **−77, −70** | **−56, −49** | **−47, −40** |
| 8 | 15 to 17 % | 22 to 27 % | −96, −96 | −103, −88 | −76, −67 | −65, −50 |

Eight would fold back 10 to 26 dB less from 1 kHz up, for nearly twice the cost. Bright notes from about 1 kHz up would gain from that with DRIVE full. A saw at 1175 Hz folds back 65 and 58 dB below the sound in the TS808 and the SD-1 at 4 steps, and 79 and 85 at 8; one at 3137 Hz 45 and 39, and 67 and 58 (`bright_notes_fold_back`). Ours stays at 4: most guitars end at about 1.2 kHz, and 8 would miss the aim of a tenth of a core for a chord.
The four pieces keep it cheap: the tone stage has nothing that bends and takes 30 sums a step, and a round of any of the others takes 22 or 23.

## What was checked

By the tests in `crates/synth-dsp/src/fx/overdrive_tests.rs`, `scripts/overdrive_circuit.py` and the checks in `plugins/driveib79/checks.sh`:

- **ngspice,** a simulator that shares no code with ours, with the same models of transistor, diode and chip, for all three versions. Small sounds are within 0.03 dB from 30 Hz to 3 kHz and 0.08 at 8 kHz, at three settings of the knobs. In 21 tones from 30 mV to 1 V, the first harmonic is within 0.21 %, and harmonics 2 to 5 are off by at most 0.14 % of the first. That is largest at 5 kHz and 1 V, where a TS9's harmonic 53 dB down comes out at 50; at 8 steps a sample it would be smaller.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places, but for the switch, which is a resistor, and the stand-ins for parts that a version lacks (10 fF and 1 TΩ).
- **A change of VERSION** in the middle of a clipped tone, each way between the three: no corner in the wave sharper than the two versions have by themselves. In silence it makes no sound.
- **Knobs** make no sound by themselves, and don't click when a host moves them in steps of 512 samples.
- **Rates** from 44.1 to 192 kHz: a tone is as loud within 0.01 dB.
- **What could throw it off:** noise ten times over full scale with knobs and VERSION jumping, and input that is no number. Every sample was solved, and it came back to rest.
- **A microvolt** more or less at the input changes a clipped tone by at most 0.02 mV.
- **Tail:** 6 s, by when the TS9, the slowest, is 84 dB below full scale after a tone three times over it.

## Against recordings of a real one

[EGFxSet](https://egfxset.github.io/) has single guitar notes through a Tube Screamer Mini, with the dry sound of each. The set names its setting: DRIVE full, TONE and LEVEL at half. It doesn't say how many volts went in, and its files' levels were evened out.
**How near the Mini is to the ones above:** a small reissue. We found no trace or diagram of it; sellers and players call it a TS808 with a 4558. So this compares with a relative, not with a pedal of 1979.

`fxmatch.py pair` plays the dry sound through ours at that setting. Two things are fitted for each note: the volts, out of six from 0.7 to 4 V at its peak, and the level, as the set's files lost theirs. So this says nothing about how loud the pedal is. dB rms off over octaves and moments:

| Note (pickup, string, fret) | The dry sound | **TS808** | TS9 | SD-1 | TS808, DRIVE at half |
|---|---|---|---|---|---|
| Bridge, 6, 0 | 10.0 | **0.5** | 0.5 | 2.5 | 3.2 |
| Bridge, 6, 3 | 10.6 | **0.7** | 0.7 | 2.3 | 2.9 |
| Neck, 5, 2 | 10.3 | **0.7** | 0.7 | 2.1 | 2.8 |
| Bridge and middle, 4, 5 | 12.1 | **0.7** | 0.7 | 2.4 | 3.5 |
| Bridge, 2, 10 | 11.4 | **0.9** | 0.9 | 1.3 | 2.7 |

- **Four of the five notes fit best at 2 V and the highest at 2.8,** though each was fitted by itself. At 1 V they are 2.2 to 3.1 dB off, at 4 V 1.4 to 2.0. The note's peak is its attack; a hot pickup, or a booster in front of the pedal, gives that much.
- **The SD-1 and a lower DRIVE are clearly further off,** so the comparison can tell such things apart. DRIVE at half fits best at 4 V, the most that was tried.
- **By octave,** ours has up to 1.9 dB more below 500 Hz and up to 1.0 less above 2 kHz. We don't know why.
- **It can't tell** a TS808 from a TS9, nor where TONE stood: at 35 and 65 % ours is 0.4 to 0.8 dB off. Nor can it tell the TONE capacitor: with 0.1 µF or 1 µF for 0.22, no note moves by more than 0.1 dB.

**What this doesn't show:** other settings, how loud the pedal is, and the SD-1. Nobody has heard ours against a real one or tried it in Logic.

## For the next one

- **TS10:** the TS9 with 220 Ω more at the first transistor's base, which measured as no difference. It would be a fourth name for the same sound, so it isn't there.
- **MXR Distortion +** ([ElectroSmash](https://electrosmash.com/posts/mxr-distortion-plus-analysis/)) and **DOD 250** (from memory; not looked up): not this circuit. One 741 amplifies, up to 46 dB in the MXR, and the diodes after it go to ground, as the Rat's do; there is no tone control. They need a netlist of their own, near [Drive-Pc79's](drive-pc79.md) but shorter, and a second source for each value. The MXR needs a model of its germanium diodes, and both need a 741: at 0.5 V/µs (ElectroSmash's figure) and with nothing to hold its output, its slew rate and its stops may well be heard. Measure them as `overdrive_circuit.py chips` does.
- **Other pedals with a 4558 or the like and diodes round it** can take the chip from `clipper` in `overdrive_circuit.rs`: a capacitor, a resistor and two controlled currents, which cost nearly nothing.
