# Filter-Mu72: how it is made

An effect plug-in based on the Musitronics Mu-Tron III: a filter that is moved by how hard you play, through a lamp and two light sensors. How to use it is in the [manual](../plugins/filtermu72/README.md).
Diagram: [filter-mu72-flow.html](filter-mu72-flow.html); select a box for what the original does and what ours does.

The name: Mu for Musitronics, 72 for the year that [the maker's own history](https://mu-tron.com/?p=1131) gives.

## Sources

| Source | Gives |
|---|---|
| [The maker's drawing](https://www.pisotones.com/MuTron-III/imgs/mutron3.jpg), dated 11/13/75, on a [page about the pedal](https://www.pisotones.com/MuTron-III/MuTronIII.htm): "the drawing" | every part with its value, but for the lamp's resistor; says that it holds for serial numbers above 02050 |
| [Patent US 3,911,776](https://patents.google.com/patent/US3911776A) (Mike Beigel, filed 1973) | how the parts are joined; no values |
| General Guitar Gadgets' [redraw](https://generalguitargadgets.com/pdf/ggg_neutron_sc.pdf) and R. G. Keen's [Neutron](http://www.geofex.com/PCB_layouts/Layouts/neutronpub.pdf) | copies to build, with the same values; a range for the lamp's resistor |
| [Aion FX](https://aionfx.com)'s Lumitron | a copy to build, with changes |
| The Music Electronics Forum, a parts list of the maker's | the lamp and its sensors, "0805", are a Hamamatsu P873-13 |
| [A second-hand reading](https://github.com/Echolivity/analogue-filters-suite) of that part's data sheet | its resistance by current, and its times. The sheet itself wasn't found |
| [Whirl-A Sound, on the light sensors](https://www.whirl-asound.com/blog/mu-tron-3-opto-information), with two pages of Hamamatsu's 1991 catalogue | what the "805A" conducts; the P873-13: up to 10 kΩ lit, 10 MΩ dark; the times of its maker's bare cells |
| [Liquitone, on a repair](http://liquitone.blogspot.com/2014/02/on-workbench-mu-tron-iii-envelope-filter.html) | the lamp's resistor in one unit, 3.9 k |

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
- **It doesn't let go at once.** The 4.7 µF empties through 47 k to the lower battery, in about an eighth of a second from full. The sensors get dark more slowly the darker they are, within a tenth of a second by two octaves after a loud note. And very loud notes leave a charge on the 2.2 µF, which holds the lamp lit for up to 1.2 s more.
- **Where it rests** is at about 400 Hz with RANGE at HIGH and 185 Hz at LOW: that is the 220 k beside each sensor.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| The lamp's resistor | the drawing: none, "value depends on characteristics of 0805". The copies: 560 Ω to 4.7 k, set by ear. One unit: 3.9 k | 3.9 k, and a knob, SWEEP, from 10 k to 560 Ω | see below |
| The amplifier's first capacitor | the drawing: 4.7 µF. Lumitron: 1 µF | 4.7 µF | the drawing. With 1 µF, 40 Hz is 3.6 dB softer at full GAIN |
| PEAK | the drawing: 150 k. Lumitron: 250 k with 390 k beside it, which comes to about the same | 150 k | the drawing |
| RANGE | the drawing: two places. Lumitron: a third, with 1 nF | two | the drawing |
| The chips | the drawing: 4558. The copies: TL072 | 4558 | the drawing. With PEAK full up, the peak is half a decibel lower with a TL072 |
| The supply | the drawing: two batteries. The copies: one, and a chip that makes −9 V | ±9 V | the drawing |
| The sensors | the drawing's 0805. Lumitron: two VTL5C3s | the 0805 | the drawing. The VTL5C3 has its own curve |

The drawing is for later units. What the first 2050 had may differ, and no drawing of one was found.

**What isn't known, and is an assumption here:**

- **How fast the sensors are.** Nobody was found who measured a pedal's. What their maker prints leaves a range at the light of a loud note:
  - The P873-13's own sheet has 4 ms to get light and 6 ms to get dark, at 20 mA and 2 kΩ, twelve times our current. By the law of Phase-Se68's sensors that is 57 and 86 ms at 26 kΩ.
  - The 1991 catalogue doesn't time the P873-13. The P1109, a bare pair of cells that Whirl-A Sound takes for the one in early pedals, has 40 and 10 ms at 10 lux, which is 15 to 45 kΩ. Most others have 10 to 40 ms to get dark.
  - Ours is the middle, by ratio: 47 and 30 ms at 26 kΩ. Where the sheet was measured, at 20 mA and 2 kΩ, that comes to 3.3 ms to get light and 2.1 to get dark, against its 4 and 6. So each way has a speed of its own, and in less light both are slower, as such cells are.
- **The lamp's resistor.** 3.9 k has support but isn't proven: a unit dated to about 1979 [had that value in it](http://liquitone.blogspot.com/2014/02/on-workbench-mu-tron-iii-envelope-filter.html), but its light sensors had been changed before, and it only sounded right with another. With 3.9 k and the data sheet's curve a sensor comes to 13.4 kΩ in the brightest light. [Whirl-A Sound](https://www.whirl-asound.com/blog/mu-tron-3-opto-information) gives about 10 k, 15 k for early ones, and shows one marked "13K".
- **Both sensors alike.** In a real one they may differ; a tenth more in one of the two integrators puts the peak 0.8 of a semitone lower, and as high.
- **The lamp:** a red LED with 1.8 V at 10 mA.
- **The 4558:** 3 MHz, 1 V a microsecond, and it stops at 8 V. Its input current is left out. The drawing names no maker, and the makers' typical speeds differ: [Raytheon](https://nuedc.org/opamp/rc4558-1994.pdf) 0.8 V a microsecond, [NJR](https://www.nisshinbo-microdevices.co.jp/en/pdf/datasheet/NJM4558_E.pdf) 1, Texas Instruments [1.7](https://aionfx.com/app/files/datasheets/texas-instruments-rc4558.pdf) and [now 2.2](https://www.ti.com/lit/ds/symlink/rc4558.pdf). Ours is NJR's, which lies between. It decides where the original would [howl](#the-howl).

What these change, by ngspice, for a loud note of 110 Hz with RANGE at LOW:

| | It opens to | Half of that after | After the note, an octave down in | Two octaves |
|---|---|---|---|---|
| As built | 3145 Hz | 23 ms | 52 ms | 96 ms |
| Getting dark as by the cell's own sheet | 3145 Hz | 23 ms | 63 ms | 142 ms |
| Getting dark as the P1109 | 3145 Hz | 23 ms | 49 ms | 85 ms |
| Getting dark 4 times as fast as built | 3145 Hz | 23 ms | 48 ms | 83 ms |
| Getting dark 12 times as fast | 3145 Hz | 23 ms | 47 ms | 80 ms |
| Cells of half the resistance | 6105 Hz | 14 ms | 48 ms | 83 ms |
| Cells of twice the resistance | 1665 Hz | 37 ms | 63 ms | 149 ms |
| Lamp's resistor 1.5 k | 7323 Hz | 13 ms | 50 ms | 84 ms |
| Lamp's resistor 10 k | 1308 Hz | 45 ms | 69 ms | 213 ms |

The times after the note count from when the filter has come down by a semitone. So the envelope's capacitor decides most of how the filter closes, and the cells the last of it; the resistor and the cells' resistance decide how far it opens.

`scripts/touch_circuit.py doubts` has what other chips and capacitors would change in the filter.

## The howl

With RANGE at HIGH and SWEEP above 0.6 the filter's peak goes past 14 kHz. There a 4558 is too slow for a loud sound, and the filter can go on howling by itself after it, as loud as the chips go. By ngspice (`scripts/touch_circuit.py loud_howl`), with PEAK full:

| The chip | After a click of 1 V it howls with the peak from | at |
|---|---|---|
| 0.8 V a microsecond | 18 kHz | 16.5 kHz |
| 1, as ours | 22 kHz | 20.5 kHz |
| 1.7 | 32 kHz | 31.5 kHz |

- **Ours was worse,** and that was the solver's fault. It looks at the chips only at the end of each step, of which there are two a sample, so a howl locked to whole steps: it began with the peak from 15.5 kHz up and sounded at 11 to 19 kHz, at 8 to 10 times full scale. At 3 MHz steps ours begins where ngspice does. Asking for a higher peak, as the steps need, took another 1 to 2 kHz off at 44.1 and 48 kHz.
- **The exact cure costs too much.** Chips that charge by the mean of a step (`Circuit::switched`) brought it back to 20 kHz, but the solver then missed samples, and loud noise with GAIN and PEAK full took three cores.
- **So we depart from the circuit,** as the howl could hurt ears and loudspeakers: the three chips get faster as the peak rises. PEAK keeps all its range. At twice their speed some settings still howl from 23 kHz up; at 2.5 times none does. We take three.
- **What it costs,** by ngspice: with PEAK full the peak is less high, by 1.5 dB at 16 kHz, 4 at 20 and 5 at 24. With PEAK at 15 k it is less than 1 dB. Below 14 kHz nothing changes, to the last bit.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Mono or stereo? | two sound paths, moved by one lamp | with a lamp each, the picture would lean to and fro. The original is mono |
| What does the envelope hear? | the mean of both sides | as if they had been mixed into the original. What is opposite on the two sides cancels |
| One circuit or two? | one | the amplifier could be solved by itself, as nothing after its chip changes what it gives. That gave the same numbers, and was a fifth slower |
| How often is what moves the filter worked out? | once a sample; the filter glides from one to the next | against four times as often, it is at most 9 cents apart for tones of 110 and 440 Hz, 28 for 3 kHz and 53 for a 3 kHz tone that clips the first chip |
| LEVEL | ours, −36 to +12 dB | the filter's output goes up to 8 V |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions): what a loud pickup gives at its peaks |
| The foot switch | off is the sound as it came, but the lamp goes on following it | the original's leaves the first amplifier and the lamp in. Ours, while off, works out that amplifier by itself and what follows it, so the filter is where the playing has it when it is switched on. That GAIN then also sets how loud the dry sound is, and distorts it, stays out: a switched-off effect here changes nothing |
| How high may the peak go? | the solver is asked for 36 kHz at most, with RANGE at HIGH | its steps put a high peak too low, and we make up for that by asking for more. With the limit the peak stops at 25.4 kHz at 44.1 kHz and 26.4 at 48, where nobody hears it. Asking for all that a peak of 32 kHz takes would make HP 11 dB too soft at 44.1 kHz |
| What of the howl after something loud? | **a departure from the circuit:** with the peak above 14 kHz the filter's three chips get faster, twice as fast at 17 kHz and three times from 20 kHz up | see [The howl](#the-howl) |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

## What was checked

By the tests in `crates/synth-dsp/src/fx/touch_tests.rs`, `scripts/touch_circuit.py` and the checks in `plugins/filtermu72/checks.sh`:

- **ngspice,** a simulator that shares no code with ours, with the same models of the chips:
  - **The sound path:** small sounds are within 0.2 dB from 30 Hz to 3 kHz and 0.45 dB at 8 kHz, in five settings of the pots and sensors. With the peak above 12 kHz, which only SWEEP turned far up reaches, HP and BP are softer than in ngspice, because putting the peak right at so coarse a step multiplies each sensor's current by tan(x)/x, x being π times the peak over the circuit's rate, and HP falls with its square. At 44.1 and 48 kHz the most is 6 dB in HP and 4.5 in BP, with the peak at 25 kHz; HP is 1 dB low at 12 kHz, 2 at 16 and 3 to 4 at 20. At 96 kHz it is under 2 dB but near the peak. Of seven tones from 0.1 to 1 V, five are within 0.02 dB, and two that HP leaves at a tenth of a volt or less within 0.33 dB, for the same reason. Harmonics 2 to 5 that are above −50 dB are within 0.1 dB.
  - **The light,** from the first chip's output to a sensor's resistance: eight tones of 0.3 s, and the silence after them. At nine moments the sensor puts the filter within 27 cents of ngspice's place, in UP and in DOWN. Both have our law for the sensors, so this says nothing about that law.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places. Ours has 10 Ω for the closed RANGE switch.
- **Silence:** after a loud note and 0.2 to 4 s of digital silence, a soft note starts within 0.4 dB of where it starts after a trace of hiss. While nothing sounds, only the envelope and the sensors go on, until the filter is within a semitone of its rest, 3 s in UP; then nothing does.
- **Off:** for steady tones from 0.01 to 1 of full scale at four settings of GAIN, in UP and DOWN, the lamp keeps the filter within 3 cents of where it is while the effect is on; for ticks of 2 ms with silence between them, within 140. Switched on under a note, the filter is within 5 cents of one that was on all along. A constant voltage at the input isn't compared: switching off forgets what GAIN's capacitor holds, so the lamp then flickers once.
- **Howling:** after a full-scale click, a burst of 5 V and noise at three times full scale, each followed by silence and by hiss at −90 dB, with GAIN full, in UP and DOWN, at 44.1, 48, 88.2, 96 and 192 kHz, over 12 places of SWEEP and 6 of PEAK: nothing howls. The loudest left is 0.02 of full scale, which is the hiss. With chips of the original's speed, 19 to 32 of the 150 cases that the tests try at each rate howl. After a soft click the filter dies away too.
- **A constant voltage** of half to one volt and then silence: a soft note 1 to 3 s later is within 1 dB of where it is after a trace of hiss.
- **Both sides** move together: a loud right side moves the left side's filter.
- **Knobs** make no sound by themselves, and don't click when a host moves them in steps of 512 samples.
- **Rates** from 44.1 to 192 kHz: as loud in each twentieth of a second within 0.3 dB.
- **Folding** at 48 kHz: 56 dB or more below the loudest harmonic for tones of 442 to 3110 Hz at up to 0.3 V with GAIN at 0.9. At full scale with GAIN full up, which asks 36 V of a chip that has 8, 53 dB or more, but for the 3110 Hz tone: 21 to 32. Four steps a sample instead of two would bring that to 35 to 37, at nearly twice the cost.
- **What could throw it off:** noise ten times over full scale with all knobs jumping, and input that is no number. Every sample was solved, and it came back to rest.
- **A microvolt** more or less at the input changes a loud tone by less than a tenth of a millivolt at full GAIN.
- **Loudness** with pink noise and the knobs where they start: within 1 dB of what goes in, in BP and HP, and 2 dB louder in LP.
- **Cost:** about 3 % of one core of an M5 Pro for a guitar or a chord in stereo, 6 % for a chord at full scale with GAIN full up. For white noise 4 to 5 %, and 10 % at the loudest. While the filter falls back in silence 0.1 %.
- **Tail:** 2 s, by when it has long been silent. What a constant voltage at the input leaves in GAIN's capacitor takes up to half a minute to go, so it is faded out then.

**Not done:** no recording of a real one with its dry sound was found, so nothing here says how near it is to one. Nobody has heard it, or tried it in Logic.
