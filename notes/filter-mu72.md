# Filter-Mu72: how it is made

An effect plug-in based on the Musitronics Mu-Tron III: a filter that is moved by how hard you play, through a lamp and two light sensors. How to use it is in the [manual](../plugins/filtermu72/README.md).
Diagram: [filter-mu72-flow.html](filter-mu72-flow.html); select a box for what the original does and what ours does.

The name: Mu for Musitronics, 72 for the year that [the maker's own history](https://mu-tron.com/vintage-musitronics/mu-tron-iii/) gives.

## Sources

| Source | Gives |
|---|---|
| [The maker's drawing](https://www.pisotones.com/MuTron-III/imgs/mutron3.jpg), dated 11/13/75, on a [page about the pedal](https://www.pisotones.com/MuTron-III/MuTronIII.htm): "the drawing" | every part with its value, but for the lamp's resistor; says that it holds for serial numbers above 02050 |
| [Patent US 3,911,776](https://patents.google.com/patent/US3911776A) (Mike Beigel, filed 1973) | how the parts are joined; no values |
| General Guitar Gadgets' [redraw](https://generalguitargadgets.com/pdf/ggg_neutron_sc.pdf) and R. G. Keen's [Neutron](http://www.geofex.com/PCB_layouts/Layouts/neutronpub.pdf) | copies to build, with the same values; a range for the lamp's resistor |
| [Aion FX](https://aionfx.com)'s Lumitron | a copy to build, with changes |
| The Music Electronics Forum, a parts list of the maker's | the lamp and its sensors, "0805", are a Hamamatsu P873-13 |
| [A second-hand reading](https://github.com/Echolivity/analogue-filters-suite) of that part's data sheet | its resistance by current, and its times. The sheet itself wasn't found |

The copies all come from the drawing or from each other, so they don't confirm it. The patent is independent, and has the same circuit.

## The circuit

The sound path is solved part by part at double the host's rate: [`touch_circuit.rs`](../crates/synth-dsp/src/fx/touch_circuit.rs), by [the circuit solver](circuit-solver.md). What moves the filter has the same parts, worked out once a sample: the follower shared with [Filter-Ma74](filter-ma74.md), [`follower.rs`](../crates/synth-dsp/src/follower.rs), and the sensors shared with [Phase-Se68](phase-se68.md), [`lamp.rs`](../crates/synth-dsp/src/lamp.rs).

| Part | Values | Ours |
|---|---|---|
| Amplifier | GAIN, 1 M, and 3.3 k and 4.7 µF into half a 4558; 120 k and 10 pF back; 120 k and 100 nF at its other input | the circuit |
| Filter, adding | 4.7 k from the amplifier, 12 k and PEAK, 150 k, from the band; 22 k from low and 22 k back; half a 4558 | the circuit |
| Filter, twice | 220 k beside a light sensor into half a 4558, with 1.8 nF back; RANGE at LOW adds 2.2 nF | the circuit; the switch is 10 Ω |
| Output | MODE takes one of the three; 15 µF, 560 Ω | no part: nothing of it is heard into an ordinary input |
| Envelope follower | 2.2 µF, 22 k, with DRIVE at DOWN 12 k beside it; half a 4558 with two 1N914s and 1 M back; 330 Ω into 4.7 µF; 47 k to −9 V | the parts, for the mean of both sides |
| Lamp driver | half a 4558 with 120 k and 120 k; for DOWN 180 k and 120 k from +9 V; the lamp and its resistor | the parts |
| Light sensors | two in one case with an LED | a law, fitted to the data sheet |
| Supply | two 9 V batteries | ±9 V, which stay there |

**What makes it sound as it does:**

- **It is a filter with three outputs,** of 12 dB an octave in LP and HP and 6 in BP, whose place is set by two resistances that change together.
- **PEAK adds as much as it narrows.** With GAIN full up in BP, the peak is 39 dB high with PEAK at 0, 46 with 15 k of its 150 k, and 62 to 64 with all of it, by ngspice.
- **GAIN amplifies up to 36 times,** by 34 dB at low notes in LP. So a loud note clips the amplifier before the filter, which then has more harmonics to sweep over.
- **The lamp's top is fixed.** However hard you play, the chip runs out of supply at about 1.6 mA in the lamp, and the filter stops at the same place.
- **It doesn't let go at once.** The 4.7 µF empties through 47 k to the lower battery, in about an eighth of a second from full. The sensors get dark more slowly the darker they are. And very loud notes leave a charge on the 2.2 µF, which holds the lamp lit for up to 1.2 s more.
- **Where it rests** is at about 400 Hz with RANGE at HIGH and 185 Hz at LOW: that is the 220 k beside each sensor.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| The lamp's resistor | the drawing: none, "value depends on characteristics of 0805". The copies: 560 Ω to 4.7 k, set by ear | 3.9 k, and a knob, SWEEP, from 10 k to 560 Ω | see below |
| The amplifier's first capacitor | the drawing: 4.7 µF. Lumitron: 1 µF | 4.7 µF | the drawing. With 1 µF, 40 Hz is 3.6 dB softer at full GAIN |
| PEAK | the drawing: 150 k. Lumitron: 250 k with 390 k beside it, which comes to about the same | 150 k | the drawing |
| RANGE | the drawing: two places. Lumitron: a third, with 1 nF | two | the drawing |
| The chips | the drawing: 4558. The copies: TL072 | 4558 | the drawing. With PEAK full up, the peak is half a decibel lower with a TL072 |
| The supply | the drawing: two batteries. The copies: one, and a chip that makes −9 V | ±9 V | the drawing |
| The sensors | the drawing's 0805. Lumitron: two VTL5C3s | the 0805 | the drawing. The VTL5C3 has its own curve |

The drawing is for later units. What the first 2050 had may differ, and no drawing of one was found.

**What isn't known, and is an assumption here:**

- **How fast the sensors are.** No measurement of this pedal's was found. The data sheet, as read by others, has 4 ms to get light and 6 ms to get dark at 20 mA, far brighter than here. Ours follow the law that fits Phase-Se68's sensors, with one speed for both ways between those times: slower in less light, as such sensors are. After a note that lit the lamp fully has stopped, the filter has come down one octave in 0.1 s, two and a half in 0.3 s, 3.4 in 0.9 s, of four; the last semitone takes ten seconds.
- **The lamp's resistor.** With 3.9 k the filter gets to about 7 kHz at HIGH and 3.2 kHz at LOW. It is within what the copies name; nothing shows what the maker put in.
- **Both sensors alike.** In a real one they may differ; a tenth more in one of the two integrators puts the peak 0.8 of a semitone lower, and as high.
- **The lamp:** a red LED with 1.8 V at 10 mA.
- **The 4558:** 3 MHz, 1 V a microsecond, and it stops at 8 V. Its input current is left out.

`scripts/touch_circuit.py doubts` has what other chips and capacitors would change in the filter.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Mono or stereo? | two sound paths, moved by one lamp | with a lamp each, the picture would lean to and fro. The original is mono |
| What does the envelope hear? | the mean of both sides | as if they had been mixed into the original. What is opposite on the two sides cancels |
| One circuit or two? | one | the amplifier could be solved by itself, as nothing after its chip changes what it gives. It was tried: the same numbers, but a fifth slower |
| How often is what moves the filter worked out? | once a sample; the filter glides from one to the next | against four times as often, it is at most 20 cents apart for tones of 110 and 440 Hz, and 39 cents for 3 kHz |
| LEVEL | ours, −36 to +12 dB | the filter's output goes up to 8 V |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions): what a loud pickup gives at its peaks |
| The foot switch | off is the sound as it came | the original's still has the amplifier in, so that GAIN sets how loud it is |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

## What was checked

By the tests in `crates/synth-dsp/src/fx/touch_tests.rs`, `scripts/touch_circuit.py` and the checks in `plugins/filtermu72/checks.sh`:

- **ngspice,** a simulator that shares no code with ours, with the same models of the chips:
  - **The sound path:** small sounds are within 0.2 dB from 30 Hz to 3 kHz and 0.45 dB at 8 kHz, in five settings of the pots and sensors. With the peak at 19 kHz, which only SWEEP turned far up reaches, HP is 2.4 dB low: that comes from putting the peak right at so coarse a step. Of seven tones from 0.1 to 1 V, five are within 0.02 dB, and two that HP leaves at a tenth of a volt or less within 0.33 dB. Harmonics 2 to 5 that are above −50 dB are within 0.1 dB.
  - **The light,** from the first chip's output to a sensor's resistance: eight tones of 0.3 s, and the silence after them. At nine moments the sensor puts the filter within 30 cents of ngspice's place in UP, and 60 in DOWN. Both have our law for the sensors, so this says nothing about that law.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places. Ours has 10 Ω for the closed RANGE switch.
- **Silence:** after a loud note and 0.2 to 4 s of digital silence, a soft note starts as loud as after a trace of hiss. The effect runs on until the filter is within a semitone of its rest: ten seconds in UP.
- **Both sides** move together: a loud right side moves the left side's filter.
- **Knobs** make no sound by themselves, and don't click when a host moves them in steps of 512 samples.
- **Rates** from 44.1 to 192 kHz: as loud in each twentieth of a second within 0.3 dB.
- **Folding** at 48 kHz: 56 dB or more below the loudest harmonic for tones of 442 to 3110 Hz at up to 0.3 V with GAIN at 0.9. At full scale with GAIN full up, which asks 36 V of a chip that has 8, 53 dB or more, but for the 3110 Hz tone: 21 to 32. Four steps a sample instead of two would bring that to 35 to 37, at nearly twice the cost.
- **What could throw it off:** noise ten times over full scale with all knobs jumping, and input that is no number. Every sample was solved, and it came back to rest.
- **A microvolt** more or less at the input changes a loud tone by less than a tenth of a millivolt at full GAIN.
- **Loudness** with pink noise and the knobs where they start: within 1 dB of what goes in, in BP and HP, and 2 dB louder in LP.
- **Cost:** for a chord in stereo, 5.5 to 6 % of one core of an M5 Pro with the knobs where they start, and 10 % at full scale with GAIN full up. For white noise, 6.5 to 7.5 %, and 18 % at the loudest. In the ten seconds before it rests 3 %, and then nothing.
- **Tail:** 2 s, by when it has long been silent.

**Not done:** no recording of a real one with its dry sound was found, so nothing here says how near it is to one. Nobody has heard it, or tried it in Logic.
