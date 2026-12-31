# Wah-Du82: how it is made

An effect plug-in based on the Dunlop Cry Baby GCB-95: one narrow peak that a foot moves. How to use it is in the [manual](../plugins/wahdu82/README.md).
The name: Du for Dunlop, 82 for the year that the GCB-95 came out. Diagram: [wah-du82-flow.html](wah-du82-flow.html); select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| Holters and Zölzer, [Physical Modelling of a Wah-wah Effect Pedal](https://www.dafx.de/paper-archive/details/fXaFOgrmG4Fm3OHNSlHn6g), DAFx-11: "the paper" | the parts of the main circuit, the transistors' gain and leakage, and what was measured on one pedal: its loudness at 116 to 127 frequencies with the pot at three places (figure 4), and level and distortion of a 719 Hz tone at 100 levels (figure 5) |
| ElectroSmash, [GCB-95 analysis](https://electrosmash.com/posts/crybaby-gcb-95-analysis/): "the analysis" | a drawing with the input's buffer, which the paper leaves out; volts at rest; the year; "Log" beside the pot |
| General Guitar Gadgets' [redraw of a Vox V847](https://generalguitargadgets.com/pdf/ggg_wah_vox847_sc.pdf) | a relative with the same coil circuit and without a buffer, to check the parts |
| R. G. Keen, [The Technology of Wah Pedals](http://www.geofex.com/Article_Folders/wahpedl/wahped.htm) | volts at rest of a real Vox-type one; how the coils differ; what the pot is like |
| Stinkfoot, [Changing the tone of the GCB-95](https://stinkfoot.se/?p=549) | the circuit boards' revisions: which have a buffer |

The paper's measurements were read off the drawing in its file, where each cross has exact coordinates, to about 0.05 dB: `scripts/measured/wah-*.txt`.

## The circuit

The whole sound path is solved part by part at each step: [`wah_circuit.rs`](../crates/synth-dsp/src/fx/wah_circuit.rs), by [the circuit solver](circuit-solver.md), at double the host's rate.

| Part | Values | Ours |
|---|---|---|
| Input buffer | an MPSA13, two transistors in one case; 1.8 M and 2.2 M set its volts | the circuit, as two transistors |
| Amplifying stage | an MPSA18 with 22 k and 390 Ω, fed through 68 k and 10 nF | the circuit |
| Coil | 0.5 H with 33 k beside it | the circuit, with 55 Ω for its wire: [the coil](#the-coil) |
| Pot | 100 k, on the pedal's axle | two resistors that move: [the pot](#the-pot) |
| Follower | an MPSA18. It drives the far end of 10 nF, whose other end is at the coil | the circuit |
| Output | at the pot's live end, through 220 nF | the circuit |

**How it moves a peak without moving a part that tunes it:** the coil and the 10 nF never change. The pot sets how much of the stage's own output the follower puts on the capacitor's far end, turned over. A capacitor that is pushed from both ends takes more current, as a larger one would. The heel gives the most of it, and so the lowest peak.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| Is there a buffer at the input? | the analysis draws it. The paper leaves it out of its drawing, but says that there is one and puts a simple high-pass in its place | yes | with it the circuit is 0.42, 0.44 and 0.33 dB rms from the measured pedal at heel, middle and toe; without it 0.72, 0.83 and 0.66, with the bass wrong. Boards before 1991 have none |
| The supply | the analysis: 9 V. The paper: 8.15 V in the table for its model; it doesn't say from where | 8.15 V | closer to the measured curves at heel and toe over all frequencies: 0.42 and 0.33 dB rms against 0.65 and 0.46. Its distortion is closer too, at most 1.7 dB off against 2.9. But near the peaks of middle and toe 9 V is closer: 0.32 and 0.29 dB against 0.92 and 0.41. So it is for the level at 719 Hz: 0.3 dB low to 1.0 high, against 0.6 to 2.1 low. The measurements don't settle it |
| The buffer's transistor | the analysis's drawing: MPSA13. An older version of its parts list: MPSA18 | MPSA13 | it hardly changes the sound: a follower either way |
| Volts at the buffer's emitter | the analysis: 3 V, with 8.6 V at the collector | 3.6 V at a supply of 9 | both can't be right with its resistors: 8.6 V means 0.4 mA through 1 k, and so near 4 V over 10 k. The collector agrees |
| Volts elsewhere, at a supply of 9 | the analysis: 4.9 V at the first MPSA18's collector, 4.3 V at the second's base. A real Vox-type one: 4.14 and 3.64 | 4.6 and 4.4 | 4.6 is between the two, 4.4 is 0.1 V above the analysis's |
| The transistors' gain | the paper: 1430. The MPSA18's range is wide | 1430 | a gain of 500 changes the fit by 0.05 to 0.11 dB |
| The emitter's resistor and the coil's | Vox: 510 Ω and 100 k. Cry Baby: 390 Ω and 33 k | the Cry Baby's | they are two pedals; the paper and the analysis agree |

### The coil

**Its wire is the only fitted value, 55 Ω.** The paper's coil has no resistance, and the peaks then come out too high. The resistance was chosen at the heel and the middle, and the toe, which was kept out, got better too:

| dB rms from the measured pedal, all frequencies and near the peak | Heel | Middle | Toe |
|---|---|---|---|
| no resistance | 0.60, 0.92 | 0.58, 1.21 | 0.37, 0.41 |
| **55 Ω of wire** | 0.42, 0.31 | 0.44, 0.92 | 0.33, 0.41 |
| a core that takes energy, 37 k | 0.28, 0.28 | 0.46, 0.91 | 0.78, 1.63 |
| 0.512 H and 53 Ω | 0.45, 0.44 | 0.29, 0.52 | 0.30, 0.38 |

A core that takes energy fits the heel better and spoils the toe, so what the pedal loses is mostly in the wire. The last row fits best, but 0.5 H is what the sources print, and coils vary by more than that.
What is left at the middle is one flank of the peak, 2.2 dB at 616 Hz: the pot may have been a hair away from the printed 0.57.

**Its core doesn't saturate, and doesn't have to.** Such coils are said to add colour when driven hard. In this circuit the coil never carries more than 0.1 mA, about a hundredth of what a small ferrite core needs by our estimate, and with an ideal coil the distortion of the 719 Hz tone is within 1.7 dB of the measured one from −40 to 0 dB. So the dirt of this pedal comes from its transistors.
That holds for this coil and this pedal. Keen says that the Fasel coils of older ones saturate sooner; we have no measurement of one.

### The pot

The pot decides how the pedal feels, and nobody has published a measured one. What the sources say:

- The analysis writes "Log" beside it, and has the peak at 750 Hz with the pot "at mid position".
- Keen says that an audio pot "comes close" but isn't quite right, and that the best candidate is "like audio, but not as extreme".

Both ask for a gentler curve than an ordinary audio pot's, which has about 15 % left at the middle, and a quarter left at the middle gives 741 Hz there. So ours is logarithmic from the toe with 25 % at the middle. By each eighth of the travel the peak is at:

| Left at the middle | Heel | 1/8 | 1/4 | 3/8 | Middle | 5/8 | 3/4 | 7/8 | Toe |
|---|---|---|---|---|---|---|---|---|---|
| **25 %, ours** | 414 | 474 | 545 | 632 | 741 | 888 | 1099 | 1444 | 2204 Hz |
| 15 %, an ordinary audio pot | 414 | 503 | 610 | 743 | 911 | 1125 | 1397 | 1746 | 2204 Hz |

The second climbs more evenly by ear; ours has more of its movement near the toe. The only evidence from a real pedal, [two recordings](#against-recordings-of-a-real-one), leans weakly the other way. **This is a choice from two descriptions, not a measurement,** and the first thing to change if a real one feels different. It should be settled before a release, because it moves what automation in a project sounds like.
The ends are the furthest that the measured pedal reached: 0.008 and 0.999 of the pot. The analysis has the sweep from 450 Hz to 1.6 kHz; the measured pedal went to 2.2 kHz.

## Decisions

| Question | Choice | Why |
|---|---|---|
| What moves it? | the treadle on the panel, the host's automation, and a foot pedal over MIDI | [below](#the-foot) |
| Mono or stereo? | two circuits under one foot | the picture stays still. The original is mono |
| Is there a switch? | ON; off is the sound as it came | the original's, under its toe |
| A lamp | shows ON | the original has none; ours needs to show its state |
| LEVEL | ours, −24 to +6 dB | at the toe pink noise comes out 6 dB louder, and a chord can clip in a host |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions): what a loud pickup gives at its peaks |
| How fast can the pedal go? | two smoothings at 16 Hz; it goes on moving in silence | a host and a controller move it in steps, a foot doesn't. It is 96 % there after a twentieth of a second |
| On the effects board of every synth? | no, a plug-in only | a ninth effect [wouldn't fit](pitch-shifter.md#decisions) |

### The foot

The effects here had no MIDI. An effect may now name one parameter as its `PEDAL` ([`outboard.rs`](../crates/synth-plugin/src/outboard.rs)), and gets controllers 4 and 11 on every channel, but no modulation wheel, which belongs to the synth on the same channel. The foot has hold at once, without the pickup that knobs have: nobody can see where a pedal is.
A project keeps where the foot was, also if the window was closed.

**Whether MIDI arrives is up to the host.** Our test host sends it to the Audio Unit, and it works there. As far as we have read, Logic Pro sends none to an ordinary effect (F-151, not tried); it does to a "MIDI-controlled effect", which goes in an instrument's slot and takes its sound from a side chain, as Talk-E77 does. That is a poor place for a pedal, so ours stays an ordinary effect.
In Logic a real pedal has to be given the parameter by a controller assignment. Nobody has tried that yet.

### Proposed, not built: a pedal that moves by itself

The original has nothing like it, so it would be ours and marked so on the panel, off at first, and take over from the treadle only while it is on.

| | What it does | Needs | For and against |
|---|---|---|---|
| **In time with the song** | rocks between two places, once per a chosen note value | the song's position, so a `Unit`, as Tape-70 is; a switch and three controls | useful at once for synths and loops, where nobody has a foot free. Recommended first |
| With the playing | opens as notes get louder | an envelope follower with its sensitivity and speed | the Mu-Tron III and the Maestro FSH-1 do this, and are [next in the list](next-effects.md#the-order) with circuits of their own. Better there |

## What was checked

By the tests in `crates/synth-dsp/src/fx/wah_tests.rs`, `scripts/wah_circuit.py` and the checks in `plugins/wahdu82/checks.sh`:

- **The measured pedal:** 0.45, 0.44 and 0.35 dB rms from it at heel, middle and toe, from 20 Hz to 20 kHz. Output level at 719 Hz is 0.6 to 2.1 dB lower, if 0 dB in the paper is 1 V rms, which it doesn't say.
- **ngspice,** a simulator that shares no code with ours: within 0.16 dB from 30 Hz to 8 kHz. The gap grows with the pitch, to 0.28 dB at 20 kHz, and goes away with finer steps. `scripts/fxmatch.py curve wah heel --measured scripts/measured/wah-heel.txt` repeats it for one place of the pedal. Tones of 0.05 to 3 V agree in level and in their second and third harmonics, and so does a tone under a pedal that goes from heel to toe in a tenth of a second, within 5 mV of a swing of 2.1 V.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places, but for the 10 pF that the solver needs inside the MPSA13.
- **Clicks and zipping:** the pedal alone makes no sound. Rocked over its whole range twice a second by a host that moves it once a block, it puts tones beside the one that plays: 123, 89, 56 and 41 dB below it in blocks of 64, 256, 512 and 1024 samples. A smooth foot does 137, 105, 59 and 50 at the same places, so the steps add a little at every size. Up to 256 samples that stays 89 dB below the tone; at 512 most of it is the movement itself, and at 1024 the steps add 9 dB.
- **After a silence** the pedal is where the foot went meanwhile, from the first sample.
- **Rates** from 44.1 to 192 kHz: as loud within 0.15 dB at 400, 750 and 2200 Hz, the foot as quick.
- **Folding,** at full scale and 48 kHz: 93 dB below the tone at worst.
- **What could throw it off:** noise far over full scale with the pedal jumping, and input that is no number. Every sample was solved, and it came back to rest.
- **Loudness** with pink noise, from heel to toe: +0.6, +1.0, +1.9, +3.3 and +6.4 dB.
- **Cost:** 4.6 to 8 % of one core of an M5 Pro for a chord in stereo, up to 10 % at full scale while the pedal moves, 15 % for white noise at full scale, 20 % for noise 10 dB over it. At rest it costs nothing.
- **Tail:** 2 s, by when it is silent.

## Against recordings of a real one

No recording gives the dry sound too, so none can test the curve. Two of [Skimel's clean ones](https://commons.wikimedia.org/wiki/File:Wahwah_crybaby_GCB95_-_clean_sound_%28various_techniques%29.ogg) of a GCB-95 ([the other](https://commons.wikimedia.org/wiki/File:Whawha_crybaby_GCB95_-_clean_sound_%28melody_emphasis%29.ogg)), through an amplifier's simulation, CC BY-SA 4.0, say how far the peak travels.
[`wah_recording.py`](../scripts/wah_recording.py) looks for our curve in every moment, with its peak anywhere from an octave below ours to an octave above:

| Sound | Peak, from the 5th to the 95th percentile |
|---|---|
| our own, rocked over its whole range | 439 to 1475 Hz |
| our own, over part of the range, 650 to 1210 Hz | 620 to 1171 Hz |
| a real one, various techniques | 391 to 1754 Hz |
| a real one, a melody | 414 to 1754 Hz |
| the same guitar as ours, with no wah | 310 to 439 Hz |

So the method finds a known range nearly right, and a second pedal's lies within ours. It spends more of its time high up: its player may have stayed near the toe, or its pot may be steeper than ours. With 15 % left at the middle ours gave 465 to 1656 Hz, which is nearer. The recordings can't tell a foot from a pot. The low end says less: a guitar alone gives such values too. With distortion after the wah, in a third recording, the method finds nothing useful.

**Not done:** nobody has heard it against a real one, played it with a real pedal, or tried it in Logic.
