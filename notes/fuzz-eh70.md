# Fuzz-Eh70: how it is made

An effect plug-in based on the Electro-Harmonix Big Muff: a stage that amplifies, two that amplify and clip, a tone control, and a stage that makes up for what that loses. VERSION chooses between four of the originals. How to use it is in the [manual](../plugins/fuzzeh70/README.md).
Diagram: [fuzz-eh70-flow.html](fuzz-eh70-flow.html); select a box for what the original does and what ours does.

The name: Eh for Electro-Harmonix, 70 for the year. Its maker says [1969](https://en.wikipedia.org/wiki/Big_Muff). Kit Rae, whose traces ours is built from, dates the first ones to [late 1969 or early 1970](https://www.bigmuffpage.com/Big_Muff_Pi_versions_schematics_part1.html), on perforated board, and its first advertisements to 1970; [ElectroSmash](https://electrosmash.com/posts/big-muff-pi-analysis/) puts its mass production there too.

## Sources

| Source | Gives |
|---|---|
| Kit Rae's traces of real pedals: [part 1](https://www.bigmuffpage.com/Big_Muff_Pi_versions_schematics_part1.html), [part 2](https://www.bigmuffpage.com/Big_Muff_Pi_versions_schematics_part2.html), [part 3](https://www.bigmuffpage.com/Big_Muff_Pi_versions_schematics_part3.html): "the traces" | every part's value, for dozens of units |
| General Guitar Gadgets' redraws: [Triangle](https://generalguitargadgets.com/pdf/ggg_bmp_tri_sc.pdf), [Ram's Head](https://generalguitargadgets.com/pdf/ggg_bmp_ram_sc.pdf), [late 1970s](https://generalguitargadgets.com/pdf/ggg_bmp_l70_sc.pdf), [Green Russian](https://generalguitargadgets.com/pdf/ggg_bmp_rusg_sc.pdf): "the redraws" | every part's value, for one of each |
| [ElectroSmash's analysis](https://electrosmash.com/posts/big-muff-pi-analysis/) | a parts list of a late 1970s one, and about 7 V at its first collector |
| [ToneTwist](https://zenodo.org/records/10891515) (Alec Wright, CC BY-NC 4.0), the recordings of a [paper of 2019](http://research.spa.aalto.fi/publications/papers/dafx19-rnn) | guitar and bass, dry and through a real one |

## The circuit

The whole sound path is solved part by part: [`muff_circuit.rs`](../crates/synth-dsp/src/fx/muff_circuit.rs), by [the circuit solver](circuit-solver.md). Its parts are [one list](../circuits/fuzzeh70/sound.txt) with a column for each version. The four versions are one circuit with other values, 4 transistors and 4 diodes each:

| Part | Triangle | Ram's Head | Late 1970s | Green Russian |
|---|---|---|---|---|
| **First stage:** into it | 33 k, 0.1 µF | 39 k, 10 µF | 39 k, 10 µF | 39 k, 0.1 µF |
| base to ground, collector to base | 82 k, 390 k | 47 k, 470 k | 47 k, 470 k | 100 k, 470 k |
| collector, emitter | 22 k, 82 Ω | 10 k, 120 Ω | 15 k, 100 Ω | 12 k, 390 Ω |
| **SUSTAIN,** 100 k: before it, and left below it | 0.1 µF, 820 Ω | 0.1 µF, 1 k | 1 µF, 1 k | 0.1 µF, 1 k |
| **The two that clip:** into each | 0.1 µF, 8.2 k | 0.1 µF, 10 k | 0.1 µF, 10 k | 0.1 µF, 10 k |
| base to ground, collector to base | 82 k, 390 k | 100 k, 470 k | 100 k, 470 k | 100 k, 470 k |
| collector and emitter of the first | 12 k, 150 Ω | 10 k, 150 Ω | 15 k, 150 Ω | 12 k, 390 Ω |
| collector and emitter of the second | 22 k, 82 Ω | 15 k, 150 Ω | 15 k, 150 Ω | 12 k, 390 Ω |
| in series with the diodes | 0.05 µF | 1 µF | 1 µF | 0.047 µF |
| collector to base, all three stages | 560 pF | 560 pF | 470 pF | 470 pF |
| **TONE,** 100 k: the bright side | 4 nF, 39 k | 3.9 nF, 22 k | 4 nF, 22 k | 3.9 nF, 22 k |
| the dark side | 39 k, 10 nF | 39 k, 10 nF | 39 k, 10 nF | 20 k, 10 nF |
| **Last stage:** base to supply and ground | 390 k, 100 k | 430 k, 100 k | 430 k, 100 k | 470 k, 100 k |
| collector, emitter | 12 k, 2.7 k | 15 k, 3.3 k | 15 k, 3.3 k | 10 k, 2.7 k |
| output capacitor | 0.1 µF | 1 µF | 0.1 µF | 0.1 µF |
| Most that it amplifies a small sound: SUSTAIN at 0, half, full; TONE at half | 28, 57, 68 dB | 26, 53, 63 dB | 27, 55, 66 dB | 19, 48, 57 dB |

The last row is ngspice's. The transistors are 2N5088 with a gain of 600 and the diodes 1N914, by their usual models. VOLUME is a factor after the circuit: a linear 100 k pot, and nothing loads it.

**What makes it sound as it does:** the diodes sit between each clipping stage's output and its input, so a stage doesn't cut off a loud sound but stops amplifying it, and the small capacitors beside them keep the treble down. After two such stages nearly everything is as loud as everything else, which is the long sustain. TONE then mixes a dark copy and a bright one, and with it at half both are weak around 1 kHz.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| Which Triangle? | the traces have many. The commonest set of values, in 60 to 70 % of them, isn't the one of the redraw, which is a later trace too (1972) | the redraw's | two sources have it, and most clones follow it |
| Its transistors | the traced one has PNP and a supply of −9 V | NPN and +9 V | the same circuit, turned over |
| Its diodes' capacitors, and the bright side's | trace: 0.05 µF and 4 nF. Redraw: 47 and 3.9 nF | the trace's | read from a real one; the two are within 6 % |
| The Ram's Head's first diodes | traces of 1975 and 1976: 1 µF. Redraw: 0.1 µF | 1 µF | the redraw's is alone |
| Its input capacitor | trace: 1 µF, "sometimes 10". Redraw: 10 | 10 µF | nobody could hear it: both pass everything that a guitar plays |
| **The late 1970s one** | the trace called the commonest, and ElectroSmash's list, agree but for collectors of 10 k. The redraw has 18 other values, and is 2 to 15 dB louder for small sounds | the trace | two against one |
| The Green Russian's last emitter | two traces: 2.7 k. Redraw: 2 k | 2.7 k | two against one; 2 k is 2.6 dB louder |
| The Ram's Head itself | trace 76#1, which has PNP transistors and −9 V too. Trace 76#2, called the commonest of 1975 to 1977, has 33 k at R2 and R8 and 470 pF | 76#1's, turned over | one had to be chosen, and both are real pedals |
| The Green Russian's capacitors from collector to base | the trace with the narrow letters: 470 pF. With the tall ones: two of 1 nF in series, 500 pF | 470 pF | up to 1.5 dB at 8 kHz apart |
| The pots | traces and ElectroSmash's list: linear, all three. Redraws: audio for VOLUME and SUSTAIN | linear | read from real ones. It decides what SUSTAIN at half means |

What isn't known changes little: with transistors of half the gain a small sound is up to 1.6 dB softer, with nearly double 0.8 louder, and a loud one the same, since the diodes decide. A guitar connected straight to the original, taken as 10 k, would lose 1 to 2 dB for the same reason. `scripts/muff_circuit.py doubts` has the whole table.

### TONE doesn't thump

As drawn, a steady current runs from the second clipping stage through TONE to ground, so the volts at its wiper depend on where it stands. Turned quickly from end to end, the drawn circuit gives a thump of 3.8 to 5.1 V. A player turns the knob slowly; a host's automation, or a new preset, doesn't.
So ours gives TONE's ground the stage's own volts at rest, and the stage the current that TONE no longer takes. As TONE has only resistors and capacitors, that changes nothing else: with the knobs still, a clipped tone is within 0.14 mV of the one from the circuit as drawn.

### VERSION

All four circuits are made beforehand, so a change asks for no memory. The new one starts from rest and plays along unheard for 60 ms, then the two cross over in 30. Only then do both take processor time. One that is asked for meanwhile has to wait until that is done. While nothing plays, it changes at once.

## Decisions

| Question | Choice | Why |
|---|---|---|
| One switch or four plug-ins? | a switch | the four are one circuit with other values |
| Which version first? | the Ram's Head | our choice. It and the late 1970s one are about as loud as each other; the other two are 4 to 7 dB louder, and ours leaves that as it is |
| All in one piece? | yes | nowhere on the way does nothing come back: each stage loads the one before it |
| How fine are the steps? | 4 a sample at 44.1 and 48 kHz, 2 at 88.2 and 96, 1 above | [the table below](#cost-and-folding) |
| Mono or stereo? | two circuits with the same knobs | a wide sound stays wide |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions): what a loud pickup gives at its peaks |
| Where does VOLUME start? | 40 % | pink noise at −18 dB then comes out 0.4 dB louder with SUSTAIN at half |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

### Cost and folding

In stereo on an M5 Pro, measured while the Mac did other work and before the solver's rounds got cheaper (F-1021): with 4 steps a guitar now takes about 5 % and white noise 12 % (F-1033). Folding is the loudest tone that isn't in the sound, against the tone that went in, with SUSTAIN and TONE all the way up, the worst of three versions and of two levels:

| Steps a sample at 48 kHz | A chord | White noise at full scale | 442 Hz | 1.1 kHz | 3.1 kHz | 5 kHz |
|---|---|---|---|---|---|---|
| 2 | 6 to 9 % of a core | 11 to 14 % | −45 dB | −42 | −37 | −30 |
| **4** | **12 to 15 %** | **19 to 25 %** | **−73** | **−59** | **−55** | **−51** |
| 8 | 20 to 24 % | 30 to 40 % | −92 | −75 | −72 | −74 |

With 4 steps, silence in the middle of a song would cost 7 %, but the plug-in stops calculating when its tail has ended. Only fewer steps would make it much cheaper: 2 a sample cost a little over half as much, and fold back 17 to 28 dB more. The circuit has no part to leave out.

## What was checked

By the tests in `crates/synth-dsp/src/fx/muff_tests.rs`, `scripts/muff_circuit.py` and the checks in `plugins/fuzzeh70/checks.sh`:

- **ngspice,** a simulator that shares no code with ours, with the same models of transistor and diode, for all four versions. Small sounds are within 0.05 dB from 30 Hz to 3 kHz and 0.2 at 8 kHz, at three settings of SUSTAIN and TONE. In 28 tones from 10 mV to 1 V, the first harmonic is within 0.1 %, and harmonics 2 to 5 within 0.3 dB; one harmonic that nearly cancels, 30 dB down, is 1.9 dB off.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places, but for 1 GΩ beside the diodes that the solver needs.
- **A change of VERSION** in the middle of a clipped tone, each way between the four: no corner in the wave sharper than the two versions have by themselves. In silence it makes no sound, and it asks for no memory.
- **Knobs** make no sound by themselves, and don't click when a host moves them in steps of 512 samples.
- **Rates** from 44.1 to 192 kHz: a tone is as loud within 0.01 dB.
- **What could throw it off:** noise ten times over full scale with knobs and VERSION jumping, and input that is no number. Every sample was solved, and it came back to rest.
- **A microvolt** more or less at the input changes a clipped tone by at most 0.05 mV.
- **Tail:** 3 s, by when it is 140 dB below full scale.

## Against recordings of a real one

[ToneTwist](https://zenodo.org/records/10891515) has guitar and bass through one Big Muff, with SUSTAIN at 5 of 10. It doesn't say which version, where TONE stood, or how many volts went in. We used the minute of it that its author also has [in a repository](https://github.com/Alec-Wright/Automated-GuitarAmpModelling), only to measure with: its licence forbids commercial use, so nothing of it is here.
[`muff_recording.py`](../scripts/muff_recording.py) tries all that isn't said and keeps what fits best, for two stretches of 8 seconds. dB rms off over octaves and moments:

| | 8 to 16 s | 38 to 46 s | with nothing behind the pedal |
|---|---|---|---|
| The dry sound | 23.8 | 17.3 | |
| Triangle | 3.7 | 3.3 | 7.6 and 8.4 |
| **Ram's Head** | **2.4** | **2.2** | 5.1 and 5.5 |
| **Late 1970s** | **2.4** | **2.0** | 4.4 and 5.1 |
| Green Russian | 3.4 | 3.1 | 7.4 and 7.9 |

- **TONE was all the way up:** every version fits best there. The recording's wave is a row of spikes, and in the 40 ms that we laid over each other, ours has nearly all of them at the same places.
- **It has less bass than ours,** 6 to 12 dB in the lowest octave. The first two columns have a high-pass behind the pedal, fitted from 100 to 400 Hz: 160 and 250 Hz for the Ram's Head and the late 1970s one. A line input of 10 k would do that to an output capacitor of 0.1 µF, at 160 Hz. That is our guess; what the pedal was plugged into isn't said.
- **So it is nearer to the two versions of the later 1970s than to the other two,** but it can't tell those two apart, and may be of a version that we don't have.
- **The volts that fit** go from 0.6 to 3 at the peaks, the most that was tried, and SUSTAIN from 0.4 to 0.6 makes less than 0.3 dB of difference: with everything clipped, neither shows.

**What this doesn't show:** TONE anywhere else, any other SUSTAIN, how loud the pedal is, and the Triangle and the Green Russian, of which no recording with its dry sound was found. A [second set](https://zenodo.org/records/10797916) there is of a home-made copy, and we haven't used it; Wikimedia Commons has only a Little Big Muff, without its dry sound, and Hugging Face nothing. Nobody has heard ours against a real one or tried it in Logic.

## The op-amp version

Of the late 1970s too, and known from the Smashing Pumpkins' "Siamese Dream" (from memory). It isn't a fifth set of values: its [redraw](https://generalguitargadgets.com/pdf/ggg_bmp_ic_sc.pdf) has a 4558 and a 741 in place of the transistors, and pairs of diodes in series around them. It would need its own circuit and its own list of steps, a model for each chip, a second source for its values, and tests of its own; [Drive-Pc79's chip](drive-pc79.md#the-chip) is a start for the models. That is about as much as building another pedal, so it is proposed, not built. It could become a fifth position of VERSION at the end of the switch, so that saved projects keep theirs.
