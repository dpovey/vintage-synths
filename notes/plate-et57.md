# Plate-Et57: how it is made

An effect plug-in based on the EMT 140: a steel plate that a coil shakes and two pickups hear, with a damper beside it. How to use it is in the [manual](../plugins/plateet57/README.md).
The name: Et for EMT, 57 for the year that the first ones were sold ([Mix](https://www.mixonline.com/technology/1957-emt-model-140-plate-reverb-383592), [Universal Audio](https://www.uaudio.com/blogs/ua/emt-reverb-history)). Diagram: [plate-et57-flow.html](plate-et57-flow.html); select a box for what the original does and what ours does.

**In short:** all 26,548 resonances of the plate up to 20 kHz are played, each with the loss that steel, air and damper give it. That costs 3 to 4 % of one core, where the same sum worked out directly costs 95 %.

## Sources

| Source | Gives |
|---|---|
| EMT, [leaflet on the 140 TS](https://www.preservationsound.com/wp-content/uploads/2013/09/EMT_140_ts_1971.pdf), April 1971: "the leaflet" | decay by frequency without damper and at two of its settings; a photo of the open plate, from which the places of the coil and the pickups are read; 1 to 4 s at 500 Hz |
| EMT, [manual with schematics](https://archive.org/details/emt_EMT_140_with_schematics_A): "the manual" | the valve amplifiers V 54 part by part, the later transistor amplifier, and the field in which the frequency response has to lie at 2 s. That page is headed EMT 140 TS, the later transistor unit |
| Kuhl, patents [US 2,923,369](https://patents.google.com/patent/US2923369A/en) and DE 1001011 | how the damper works: a thin porous sheet whose resistance to air is about that of the air itself |
| Russo, [thesis on the EMT 140](https://projekter.aau.dk/projekter/files/517547034/Master_Thesis_Russo.pdf), Aalborg 2021 | formulas for what steel, air and a porous sheet take, after Cummings, and Arcas and Chaigne; the damper's distances |
| Allard and Champoux, 1992 | sound in a porous stuff. Russo's print of it has an error, so the original formula is used |
| Greg Hopkins, [responses of a real EMT 140](https://oramics.github.io/sampled/IR/EMT140-Plate/): "the recording". Their licence is stated only on that page, which isn't Hopkins' own: Creative Commons Attribution, without a version | 15 measured responses of one unit, at five damper settings and three tone settings |

**Measured responses exist,** then, and that page's licence allows use with credit. They measure ours and aren't in this repository: a stored response couldn't move its damper. Arcas and Chaigne's own paper of 2010 wasn't to be had, and is known here through Russo.

## Which method

Cost is for stereo at 48 kHz, on one core of an M5 Pro, counted in the processor's cycles at 4.5 GHz.

| Method | Cost | Dispersion, density | Damper that moves | Verdict |
|---|---|---|---|---|
| A stored response | not measured | as recorded | no, only a crossfade between recordings | can't do what the original does |
| A feedback network, as in our [room](../crates/synth-dsp/src/fx/reverb.rs) | 0.2 % | none by itself; needs chains of all-passes, set by ear | yes | an imitation |
| The plate on a grid of 251 by 125 points | 68 %, without losses or damper | wrong near the top, where the grid is coarse | yes | dear, and less exact |
| Every resonance at every sample | 95 % | exact | yes | the reference |
| **Every resonance, in narrow bands** | **2.9 %, 4.1 while the damper moves** | as the reference | yes | built |

**How the bands save that much:** the input is cut into bands about 500 Hz apart, and a resonance inside its band turns slowly enough to be worked out once in 32 samples. The filters that cut and join the bands blur only the first 8 ms. That part is known beforehand, so a short filter puts it right, from the first sample on and without latency.

Against the reference the whole is off by −51 to −82 dB, by setting and time: most with DARK at 0.8 s. While the damper moves it is about −53. With losses that suit it exactly, the method alone is off by −101 dB after the start and −73 dB in it; the rest comes from eight neighbours sharing a loss.
It is good enough to be the only quality, so there is no finer one for bounces.

## The plate

Steel, 2 m by 1 m by 0.5 mm, free at its edges. The frequencies come from Warburton's formula of 1954, which treats the two directions as beams.

- **Density:** 1.42 resonances in each hertz from 50 to 300 Hz, and 1.31 to 1.32 above, so as many at the top as at the bottom. In a room they grow with the square of the frequency.
- **Dispersion:** treble runs faster through steel. 12 kHz reaches the left pickup after 1.4 ms and 750 Hz after 6.2; the right one, which is further away, after 2.0 and 8.8. The recording shows the same order.
- **Two sides:** both are as loud within 0.2 dB, and alike by only −0.1 to −0.2, where 1 is mono and 0 is unrelated.

### How long it rings

Four things take energy. Shares at 2 s, per second:

| | 125 Hz | 500 Hz | 2 kHz | 8 kHz |
|---|---|---|---|---|
| Heat that flows through the steel | 0.59 | 1.27 | 1.37 | 1.38 |
| Sound that the plate gives off | 0.03 | 0.06 | 0.14 | 0.40 |
| Everything else in the steel, one fitted number | 0.04 | 0.14 | 0.57 | 2.29 |
| **The damper** | 2.74 | 1.98 | 0.78 | 0.18 |

The damper is a thin porous sheet. The plate pushes the air in the gap through it, and that takes energy: more as it comes nearer, and most from the bass. DECAY sets the distance: 6.6 mm for 1 s, 11.7 for 2, 17.1 for 3, and 47 at the knob's end.

**The two values for heat are fitted,** and 28 and 31 % lower than tables of steel give. At high frequencies ours takes 1.38 per second, and Russo's values for SAE 1010 steel 3.59. So the fit may hide another error.

**DARK's own loss takes four fitted numbers.** One is the share that the steel takes, as for BRIGHT. The second lets it level off above about 12 kHz. The other two are a loss of 0.16 per second below about 150 Hz. That may be what the wires holding the plate take: Russo names such losses, calls them the hardest to model, and leaves them out.
BRIGHT has no such loss, because EMT prints nothing below 100 Hz without damper. Its lowest notes may therefore ring too long.

Seconds to fall by 60 dB, EMT's print and ours with BRIGHT:

| | 125 Hz | 250 | 500 | 1 kHz | 2 | 4 | 8 | 12.5 |
|---|---|---|---|---|---|---|---|---|
| "1 s", printed | 0.79 | 0.87 | 0.90 | 1.08 | 1.18 | 1.23 | 1.03 | 0.77 |
| ours | 0.82 | 0.83 | 0.90 | 1.03 | 1.19 | 1.27 | 1.12 | 0.84 |
| "2 s", printed | 1.69 | 1.62 | 1.90 | 2.15 | 2.21 | 2.03 | 1.60 | 1.25 |
| ours | 1.91 | 1.82 | 1.90 | 2.13 | 2.33 | 2.17 | 1.61 | 1.16 |
| without damper, printed | 8.90 | 6.21 | 4.77 | 3.92 | 3.21 | 2.49 | 1.72 | 1.31 |
| ours | 9.08 | 5.75 | 4.62 | 3.99 | 3.32 | 2.52 | 1.70 | 1.21 |

Over all 25 printed frequencies ours is 6.7, 7.2 and 4.3 % off on average (rms). The worst is 20 %, at 50 Hz with the damper near. EMT itself allowed 8 % for the decay time.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| How fast does treble die away? | the leaflet, without damper: 2.5 s at 4 kHz. The recording: 1.4 s | both, on the switch PLATE. BRIGHT, the leaflet's, is the default | below 500 Hz the two agree within about 15 %. Why the treble differs isn't known: another sheet of steel, age, or the recording's chain |
| How much goes as heat? | Russo's formula; its two values depend on the sort of steel | both fitted, to the leaflet and the recording at once: [above](#how-long-it-rings) | EMT doesn't say which steel it used |
| How far does the damper go? | the leaflet: to about 1/8 inch, and the decay from 1 to 4 s. Russo, after Arcas: 11 to 66 mm | 3.5 to 47 mm with BRIGHT, to 105 with DARK | the distance that fits the curves. So it is a fitted number and not a measured one |
| How dense is the sheet? | the patent: about the air's own resistance, 413 in SI units | 210 | fitted. Distance and resistance can partly stand in for each other |
| The coil's weight and the pickup's resonance | no source | 0.19 g; 494 Hz, broad | fitted to the middle of the manual's field: [below](#the-amplifier) |

## The amplifier

The V 54 from the manual's drawing, as it is for small sounds: one E 81 L drives the coil, and two EF 804 S with an E 80 CC lift what the pickups give. It turns the treble up by 17 dB on the way in, and the bass on the way out.
Each stage is a formula from its parts. [`plate_circuit.py`](../scripts/plate_circuit.py) has the same drawing typed for ngspice: within 0.3 dB on the way in and 0.6 dB on the way out, from 50 Hz to 15 kHz, and within 0.3 dB from 100 Hz to 10 kHz.

**The whole unit lies within EMT's field** at 2 s, on both sides, from 63 Hz to 12.5 kHz. The field is the transistor unit's, and ours has the valve amplifier. The coil's weight and the pickup were fitted so that the whole lands in its middle: this says that the model can do it, and doesn't prove those two numbers.

BASS CUT is the amplifier's own switch: a capacitor into 50 k. Its parts give 6.3, 11.3 and 16.2 dB at 50 Hz, which is what ours does. The −4, −10 and −16 dB printed in the manual belong to the transistor amplifier: they are for 80 Hz, and its capacitors are others.

Left out: the transistor amplifier EMT 162 and its 2:1 compressor, because the page with its curves is missing from the scan; distortion, which EMT puts below 1 %; the springs' pull, and the plate's swaying on them below 20 Hz.

## For the song

What a cover of the 1980 Doctor Who theme asks of it. The BBC Radiophonic Workshop had two EMT 140s, "typically set to between two and three seconds". All measured through the plug-in at 48 kHz, with DECAY at 2.5 s and MIX at 100 % unless said.

| Need | Setting | Measured |
|---|---|---|
| A stereo return from one sound | MIX 100 % on a send | the sides alike by −0.12; none of the dry sound |
| 2 to 3 s in the middle | DECAY 2.0 to 3.0, which puts the damper at 11.7 to 17.1 mm | by the formulas, 1.8 to 2.3 s from 125 Hz to 4 kHz with DECAY at 1.9 |
| Pre-delay | 40 ms, up to 250 | the reverb comes that much later, and differs from the one without by less than −70 dB |
| Clear low notes | BASS CUT 2 or 3; MIX about 20 % on an insert | a steady low E (82 Hz) comes back 8 or 12 dB quieter than at 0, 500 Hz only 0.6 or 1.7 |
| A note played backwards into it | any DECAY; turn the whole round afterwards for a reverb before the note | the note swells to its end and the tail goes on from there, falling by about 20 dB a second, without a gap |

For the gulp before each bass note, put it between two [Tape-70s](../plugins/tape70/README.md#the-backwards-reverb-gulp).

## Decisions

| Question | Choice | Why |
|---|---|---|
| Is anything random? | no | a bounce is the same to the last bit each time |
| What moves with the damper? | the losses of what already rings, over 30 ms | as in the steel: a tail shortens at once when the damper comes near, and no sound is added |
| How loud? | pink noise at 2 s comes out 1.4 dB quieter than it goes in; no make-up when DECAY moves | the original changes its level too |
| Mono or stereo in? | left and right go in as one | the original has one coil |
| What is the host told about the tail? | how long the lowest notes ring at this setting, from 1.7 s with DECAY at 1 to 32 at its end; PRE-DELAY comes on top | bounces stop there. It is reckoned to 72 dB, because a low note can swell after its end. An Audio Unit's host may ask before the first block, and is told when a knob changes the tail; a VST3's host has to ask |
| How is the work shared out at high rates? | at 96 and 192 kHz the bands take turns, 32 samples apart | the work of a step would otherwise fall into one short block |
| On the effects board of every synth? | no, a plug-in only | there is [no room for a ninth](pitch-shifter.md#decisions) |

## What was checked

By `crates/synth-dsp/src/fx/plate_tests.rs`, the tests in `modal.rs` and `plugins/plateet57/checks.sh`:

- **Every time the same:** in blocks of 1 to 24,000 samples to the last bit; through the offline host twice and as a bounce, with the damper moving.
- **Rates:** third-octave levels at 44.1, 96 and 192 kHz are within 0.01 dB of those at 48.
- **Tail and silence:** the effect slot, which stops after a while of silence, keeps the whole tail, within 7 parts in ten million. A soft note after digital silence comes out as on a new plate, to −229 dB.
- **The damper moving while it sounds:** no click. What rang at 17 dB a second falls at 46 after the move, and nothing jumps.
- **Nothing is allocated or freed** while it runs, with knobs jumping. Resonances below −400 dB stand still, so a fading tail costs no more than sound.
- **A low note at the tail's end:** 31 and 41 Hz, held for 4 s, are at least 64 dB down when the tail is said to end: both plates with DECAY at 4.5, DARK at 2 and BRIGHT at 1.
- **Knobs that move:** with a tone of 220 Hz, what lies above 2 kHz stays at −95 dB when PRE-DELAY jumps and −75 when it is drawn across its range (−105 when nothing moves). The damper goes 63 % of its way in 30 ms.
- **Cost:** in % of one core with noise, and the block of 32 samples that 999 of 1000 stay under. Cycles counted at 4.5 GHz, on a busy computer. By the clock on the wall the median block at 48 kHz took 4.6 to 5.1 % there: other work slowed it, and a quiet computer hasn't been measured.

| | 48 kHz | 96 kHz | 192 kHz |
|---|---|---|---|
| one plate | 2.9, block 5 | 4.4, block 9 | 8.1, block 16 |
| its damper moving | 4.1, block 7 | 6.3, block 13 | 11.4, block 22 |
| four plates on one core, dampers moving | 16, block 22 | 25, block 38 | 45, block 76 |

- **Start:** the tables for a sample rate take 0.2 s to work out at 48 kHz and 0.7 s at 192, once for all plates in a project, when the plug-in starts and not while it plays.
- **An independent sum** of the lowest resonances, written in Python, decays as the engine does within 0.05 s in every third of an octave from 63 to 250 Hz.

## Against recordings of a real one

The recording's five damper settings, with DARK. Seconds to fall by 60 dB:

| | 125 Hz | 250 | 500 | 1 kHz | 2 | 4 | 8 | 12.5 |
|---|---|---|---|---|---|---|---|---|
| its second setting | 1.96 | 1.98 | 2.10 | 2.05 | 1.64 | 1.28 | 0.94 | 0.71 |
| DARK at 2.0 s | 2.16 | 2.01 | 2.00 | 2.01 | 1.79 | 1.33 | 0.89 | 0.71 |

Over the five settings ours is about 8 % off (rms), and at most 20 %. With the damper far away, by tone setting at its two longest settings:

| | 40 Hz | 50 | 63 | 80 | 100 |
|---|---|---|---|---|---|
| recorded, s | 20 to 37 | 13 to 21 | 11 to 18 | 9 to 15 | 8 to 13 |
| DARK | 22 | 19 | 16 | 13 | 10 |
| BRIGHT | 23 | 20 | 17 | 14 | 11 |

The recorded ones are extrapolated, because the recordings stop after 6 to 7 s. DARK's loss was fitted to these recordings, so they don't test it. In loudness the recorded unit falls out of EMT's field at 5 kHz at all three tone settings, by 1 dB at the brightest and 13 at the darkest. We don't know its equaliser or chain, and ours follows EMT there.

**Not done:** nobody has heard it, alone or against a real one; it hasn't been tried in Logic.
