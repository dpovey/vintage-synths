# Filter-Ma74: how it is made

An effect plug-in based on the Maestro FSH-1 Filter/Sample Hold: a filter with a narrow peak that is moved by how loud the sound is, or to a new place at each beat of a clock, by chance. How to use it is in the [manual](../plugins/filterma74/README.md).
Diagram: [filter-ma74-flow.html](filter-ma74-flow.html); select a box for what the original does and what ours does.

The name: Ma for Maestro, 74 for the year. Tom Oberheim, who designed it, [lists it under 1974](https://tomoberheim.com/historical-products), first as his own Voltage Controlled Filter and then "released under the Maestro brand". Dealers date single units to 1974 and 1975.

## Sources

| Source | Gives |
|---|---|
| General Guitar Gadgets, [redraw of the original](https://generalguitargadgets.com/pdf/ggg_fsh_sc_orig.pdf): "the redraw" | every part, with its number |
| Matrixsynth, [photographs of a unit for sale](https://www.matrixsynth.com/2022/04/vintage-tom-oberheim-designed-maestro.html), one of its board: "the photograph" | the colour bands of some capacitors, how many there are of each, the kinds of chips and transistors |
| GGG's [version to build](https://generalguitargadgets.com/pdf/ggg_fsh_sc.pdf) and its [instructions](https://generalguitargadgets.com/pdf/ggg_fsh_instruct.pdf) | the changes that builders make; the pins' volts in one that was built |
| Tonepad's FSH-1 (2006), PedalPCB's [Minnow](https://docs.pedalpcb.com/project/PedalPCB-Minnow.pdf), Madbean's Batwing, PCB Guitar Mania's | four drawings of copies |

**All the drawings are of one family:** Tonepad says that its changes came from GGG's site, and the others have the same changes. So they don't confirm each other, and the photograph is the only independent evidence for a value. A service manual is for sale, and nobody here has seen it.

## The circuit

The sound path is solved part by part at double the host's rate: [`hold_circuit.rs`](../crates/synth-dsp/src/fx/hold_circuit.rs), by [the circuit solver](circuit-solver.md). What moves the filter has the same parts, worked out once a sample by formulas for two small blocks, [`follower.rs`](../crates/synth-dsp/src/follower.rs) and [`clocked.rs`](../crates/synth-dsp/src/clocked.rs).

| Part | Values | Ours |
|---|---|---|
| Input follower | an MPS5172; 47 nF, 100 k to ground, 10 k; 22 k to −8 V; out through 150 nF | the circuit |
| Filter | two CA3080s in a ring. 100 k and 3.3 k divide what goes into each; the first charges 1 nF, the second 27 nF. A 2N4303 with 12 k follows the 1 nF; 1 M goes from it to the first chip | the circuit; each chip is a pair of transistors with a current that something else sets |
| Output | 3.3 k, 150 nF, 100 k to ground | the circuit |
| Envelope follower | FILTER RANGE, 100 k; 22 k into a 741 with two diodes and 1 M; 3.3 k into 4.7 µF, which leaks through 100 k | the pot and the 22 k are in the circuit, as they load it; the rest is the parts, for the mean of both sides |
| Clock | a 741; S/H SPEED, 2 M, with 330 k into 150 nF; back by 3.3 k and a diode; it turns at 47/69 of its output | the parts |
| Sample and hold | noise through a 10 k trimmer; a 2N4303 as a switch, 47 nF, another 2N4303 with 22 k that follows it | the parts; the capacitor doesn't leak |
| Volts to current | a 2N3906, driven by 22 k from the envelope or from what is held, and by 1 M from +9 V; 2.7 M and 150 nF at its collector; 22 k to each chip | the parts |
| Supply | two 9 V batteries; the filter behind 470 Ω | ±8 V and ±9 V, which stay there |

**What makes it sound as it does:**

- **It is a band-pass,** though the sources call it a low-pass: the sound is taken after the first capacitor in the ring. It lets a narrow band through, about 19 dB louder than it went in, and takes the rest down on both sides.
- **The peak is always as narrow, wherever it is:** 306 Hz to 9.9 kHz at 3 to 100 µA in each chip, and 19.2 dB high at all of them, by ngspice.
- **A loud sound flattens the peak.** Each chip sees a thirtieth of the volts, and still bends: at 10 µA, a tone of 1 kHz gives 85 mV for 10 mV, but only 1.4 V for 1 V.
- **It falls back quickly.** The capacitor of 4.7 µF would take half a second to empty through its 100 k. The transistor that turns its volts into current empties it through 22 k, in about a tenth of a second.
- **The envelope loads the sound.** The range pot's wiper goes through 22 k to a point that the 741 holds at ground, so with FILTER RANGE high the 150 nF before the pot lets less bass through, to the filter as well.
- **At rest the peak is at about 320 Hz,** as 1 M from the battery always gives the chips 3 µA.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| The filter's larger capacitor | the redraw and Tonepad: 0.03 µF. GGG's parts list: 0.033. Minnow and Batwing: 27 nF | **27 nF** | the photograph shows red, violet and orange. 33 nF would put the peak 10 % lower |
| The clock's capacitor | the redraw and PCB Guitar Mania: 150 nF. GGG's version to build, Tonepad and Minnow: 330 nF, GGG's with half the resistance | 150 nF | a [photograph of a second board](https://cdn.shopify.com/s/files/1/0370/1873/0628/files/Maestro_inside_Wide.jpg) shows brown, green and yellow there |
| How quickly it falls | the redraw: 100 k to ground. The copies: 10 k or 47 k and a pot to −9 V, called DECAY | the redraw's | the original has no such knob; it is a builder's change |
| How quickly it rises | the redraw: 3.3 k. The copies: 330 Ω and a pot, called ATTACK | the redraw's | the same |
| How high the peak is | the redraw: 1 M. The copies: a pot, called RESONANCE | the redraw's | the same |
| The field-effect transistors | the redraw: 2N4303. The copies: J201, 2N5457 | 2N4303 | the peak is at the same place within 1.2 % with any of them |
| S/H SPEED's kind of pot | GGG: linear. Tonepad: reverse logarithmic | linear | one drawing against another, and nobody has measured one |
| 330 Ω for the envelope follower's 1 M | only PCB Guitar Mania's | 1 M | the follower wouldn't amplify; a misprint, probably |

The photograph also bears out 47 nF at three places, 1 nF, 4.7 µF, two CA3080s in round cases, three 741s, three transistors in black round cases, and two batteries.

**What isn't known, and is a guess here:**

- **How loud the noise is.** It comes from a transistor "selected for noise" that is driven backwards until its junction breaks down. Ours has 3 V rms after its amplifier, so the filter's places are spread as wide as that makes them.
- **Where the two trimmers inside stood.** One sets how much of the noise is taken, the other where its middle is. They are knobs here, S/H SPREAD and S/H MIDDLE, and start where the peak goes from 145 Hz to 3.9 kHz, half of the time between 0.8 and 2.5 kHz.
- **The 2N4303s:** 7 mA and 3 V, the middle of what the type may be.
- **Where the 741s and the CA3080s run out of supply:** 1 V short of it, by their data sheets.

What these change in the filter is little: `scripts/hold_circuit.py doubts` has the table for the capacitor, the battery, the gain and the transistors.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Mono or stereo? | two sound paths, moved by one envelope and one clock | with an envelope each, the picture would lean to and fro. The original is mono |
| What does the envelope hear? | the mean of both sides | as if they had been mixed into the original. What is opposite on the two sides cancels |
| A model of the CA3080 | a pair of transistors, and mirrors that lose nothing | with the chip's eleven transistors in ngspice the peak is 3.5 to 5 % higher, less than a semitone, and as high and as narrow |
| How often is what moves the filter worked out? | once a sample; the filter glides from one to the next | against four times as often, it is at most 2 cents apart for tones of 110 and 440 Hz at 0.3 V, and 98 cents at the start of a 3 kHz tone at full scale |
| Can the clock follow the song? | yes, SONG SYNC, off at first | ours. The chips step on the beat; while the song stands still, its tempo goes on |
| The changes that builders make | left out: no DECAY, ATTACK or RESONANCE | the original has none of them |
| LEVEL | ours, −24 to +12 dB | the peak is 19 dB high, so what a sound comes to depends on whether the peak meets it |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions): what a loud pickup gives at its peaks |
| The foot switch | off is the sound as it came | the original's also takes the pedal out |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

## What was checked

By the tests in `crates/synth-dsp/src/fx/hold_tests.rs`, `scripts/hold_circuit.py` and the checks in `plugins/filterma74/checks.sh`:

- **ngspice,** a simulator that shares no code with ours, with the same models of chips and transistors:
  - **The sound path:** small sounds are within 0.3 dB from 30 Hz to 8 kHz while the peak is at 3 kHz or lower, and the peak is within 1.1 % of its place at every current. With the peak at 10 kHz the flanks are up to 0.6 dB low, at 15 kHz up to 1.1. That comes from putting the peak right at so coarse a step. Seven tones from 10 mV to 1 V are within 0.1 dB, and harmonics 2 to 5 that are above −60 dB within 0.5 dB.
  - **The whole pedal in FILTER,** from the jack to the current in the chips, with the envelope loading the sound: nine tones of 0.3 s, from 41 Hz to 3 kHz, and the silence after them. At seven moments the current is within 2 %, with two exceptions: a hundredth of a second into the 41 Hz tone it is 3 % low, and for a 3 kHz tone at full scale it is up to 5 % high.
  - **Sample and hold:** what is held and given on is within 1 mV, and the current that makes of it within 0.5 %. The clock is 2 % slower than ngspice's, whose 741 turns a little before it should; the pulse is within 2 %.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places, but for the diode at the chips' bias pins, which ours has where the current is worked out.
- **The beat:** with SONG SYNC the filter jumps once at each beat, 6 to 9 samples after it, also inside a host's block: blocks of 256, 1024 and 4096 samples give the same sound as blocks of 32.
- **Silence:** after a loud note and 0.2 to 3 s of digital silence, a soft note starts within 0.3 dB of where it starts after a trace of hiss. The effect runs on until the envelope is empty, about a second, and then rests.
- **Both sides** move together: a loud right side opens the left side's filter.
- **Knobs** make no sound by themselves, and don't click when a host moves them in steps of 512 samples.
- **Rates** from 44.1 to 192 kHz: as loud in each twentieth of a second within 0.25 dB.
- **Folding** at 48 kHz: about 67 dB or more below the tone, but for one case: a 5 kHz tone at full scale with FILTER RANGE all the way up, where it is 36 dB below. That tone drives the first chip out of its supply. Four steps a sample instead of two would bring it to 59 to 73, at about twice the cost.
- **What could throw it off:** noise ten times over full scale with all knobs jumping, and input that is no number. Every sample was solved, and it came back to rest.
- **A microvolt** more or less at the input changes a loud tone by less than a microvolt.
- **Loudness** with pink noise, LEVEL at −3 dB: 1.3 to 2.2 dB softer than what goes in, in either mode.
- **Cost:** 3.0 to 3.8 % of one core of an M5 Pro for a chord in stereo, 3.8 to 5.4 % for white noise, measured while the Mac was busy with other work. At rest it costs nothing.
- **Tail:** 2 s, by when it has long been silent.

**Not done:** no recording of a real one with its dry sound was found, so nothing here says how near it is to one. Nobody has heard it, or tried it in Logic.
