# Phase-Mx76: how it is made

An effect plug-in based on the MXR Phase 100: ten stages that turn the sound's phase, six of them moved by LEDs that shine on light sensors. How to use it is in the [manual](../plugins/phasemx76/README.md).
Diagram: [phase-mx76-flow.html](phase-mx76-flow.html); select a box for what the original does and what ours does.

The name: Mx for MXR, 76 for the year, on which the sources disagree. [Guitar World](https://www.guitarworld.com/magazine/out-box-guitar-world-celebrates-time-honored-history-mxr-effect-pedals) and [CRAVE Guitars](https://www.craveguitars.co.uk/home/features/effects/feature-1982-mxr-phase-100/) say 1975, [Tonepedia](https://tonepedia.com/?p=2749) 1976, and an owner [wrote in July 1981](https://www.muzines.co.uk/articles/taking-control-of-your-mxr-phase-100/5304) of having had one for about five years. Phase-Mx75 is taken, by the Phase 45.

## Sources

| Source | Gives |
|---|---|
| General Guitar Gadgets' [drawing](https://generalguitargadgets.com/pdf/ggg_p100_sc.pdf) of 3 February 2009 and its [project page](https://generalguitargadgets.com/effects-projects/phase-shifters/mxr-phase-100/) | every part's value, what the switch's places join, and that it is a copy of an original, not of Dunlop's later one |
| General Guitar Gadgets' [building instructions](https://generalguitargadgets.com/pdf/ggg_p100_instruct.pdf) of 27 June 2014 | the switch's places; that it has ten stages; that some builds oscillate |
| [Effects Database](https://www.effectsdatabase.com/model/mxr/m107) | words of an old MXR catalogue: ten stages, and an Intensity control that sets the sweep's width and adds regeneration. Its figures: 1080° of phase shift, 500 k in, 3 k out, 1.6 mA |
| Dunlop's [manual](https://statics.qloud.ar/casa-libertella-03-2020/71973-m107.pdf) of its reissue | the same 500 k and 3 k, but 180° and 6 mA |
| PerkinElmer's data sheets of the [VTL5C3](https://akizukidenshi.com/goodsaffix/vtl5c3.pdf) and VTL5C3/2 | how quickly the sensors follow the light, and the LED's volts |
| [Vactrols measured one by one](https://modularsynthesis.com/vactrols/vactrols.htm) | what two old VTL5C3/2 come to conduct, from 1 to 40 mA |
| Texas Instruments' data sheet of the [TL022](https://www.ti.com/lit/ds/symlink/tl022.pdf) | the op-amps' speed and reach |

No maker's drawing was found, and nobody else's that could be opened. The old catalogue's figures agree with this one: six moving stages of 180° make 1080°, 480 k meets what comes in, and the mixer gives it out through 3.1 k.

## Which version

Ours is the **one that General Guitar Gadgets drew: an original with TL022 op-amps**. Forum posts say that the first ones, with MXR's name in script, and later ones differ in the mixer and in some of the sweep's resistors; no drawing of those was found.

| Question | The sources | Ours | Why |
|---|---|---|---|
| Stages | sellers' pages say six | ten, of which six move | the drawing, the building instructions and the old catalogue. The other four have fixed resistors |
| Outputs | one on the drawing and in owners' photographs | one | |
| Op-amps | TL022, or 1458 or 4558 in its place | TL022 | the first on the drawing. It is so slow that the top notch lies 8 to 9 % lower than with a quick one |
| The sensors | 21L312, VTL5C2/2 or VTL5C3/2 on the drawing; a repairer found three VTL5C3/2 in a real one | VTL5C3/2 | the real one, and two of them have been measured. No data sheet of a 21L312 was found |
| The switch | the drawing doesn't number its places; the building instructions do | 1 wide, 2 wide with feedback, 3 narrow, 4 narrow with feedback | the instructions' table, with the pads on their picture of the board |
| The trimmer CENTER | nobody says where it stands | 30 % of its way | there a slow sweep goes furthest, 4.5 times. [One figure](#what-the-sources-leave-open) hints at a dimmer light |

## The circuit

Volts are from half the supply, where the sound path rests. [`hundred_path.rs`](../crates/synth-dsp/src/fx/hundred_path.rs) has the sound path as formulas, at four times the host's rate, twice from 50 kHz up, and the host's own from 150 kHz up. The [circuit solver](circuit-solver.md) plays the sweep, [`hundred_sweep.rs`](../crates/synth-dsp/src/fx/hundred_sweep.rs), about 3000 times a second. Both read their values from [`circuits/phasemx76`](../circuits/phasemx76).

| Part | Values | Ours |
|---|---|---|
| Input | 10 nF into 470 k, and an op-amp that makes it half as loud again (20 k, 10 k, 300 pF) | the circuit |
| Two fixed stages | 10 nF and 20 k, 10 k and 10 k at the op-amp | the circuit |
| Six that move | the same with 100 k beside a sensor | the circuit, with the sensors [below](#the-light-and-its-sensors) |
| Two fixed stages | as the first two | the circuit |
| Feedback, in places 2 and 4 | from the ninth stage through 15 k into the third | the circuit. The switch takes 10 ms to go over, where a real one clicks |
| Mixer | 6.2 k from the input amplifier and from the last stage, 1 µF, 150 k | the circuit, and 1 M for what follows |
| Supply | 15 µF (C14) beside it, and a 1N914 (D1) against a battery put in the wrong way round | a steady 9 V: neither is in the sound |
| Sweep | one op-amp fills and empties 15 µF through the SPEED pot; four transistors turn its volts into a current for three LEDs in a row | the circuit, with the op-amp's stops |

**Five notches:** ten stages turn the highest pitches five times round, and where the sum is half a turn too many a pitch cancels. With the sensors at 10 k the notches lie at 189, 625, 1277, 2576 and 7781 Hz. The fixed stages hold the lowest and the highest nearly still, and the ones between move. Between notches a pitch comes out 3.1 dB louder than it went in at most; with feedback, up to 12.5.

**Without feedback it is clean up to full scale.** An op-amp stops 2.5 V from the middle, by the data sheet's 26 V out of 30, and a tone of 1 V gets no stage that far. With feedback one does where the sweep has a peak on it: from 0.35 V at 2 to 4 kHz, 0.42 V at 1 kHz and 0.54 V at 200 Hz. At 1 V its harmonics are then 21 to 27 dB below it. At 2 V, with feedback or without, the third harmonic of 1 kHz is 6 to 29 dB below the tone.

### The light and its sensors

[`led_cell.rs`](../crates/synth-dsp/src/led_cell.rs) knows nothing of this pedal. An LED shines at once as its current says, so all the lag is the sensor's.

| | From | Ours |
|---|---|---|
| What it comes to conduct, 1 to 40 mA | two VTL5C3/2, both sensors of each, at modularsynthesis.com | their middle: 48.5 µS at 1 mA, 1090 at 40 |
| The same below 1 mA | we found no measurement | on as the curve of the VTL5C3's data sheet goes, which warns that a unit may conduct far less at 1 mA and below |
| How quickly it follows | the sheet's four curves for light that goes on and off at 10 and 40 mA | in the light it conducts 3.3 µS more every millisecond for each milliampere; in the dark it loses `0.0188 * µS^1.577` a millisecond. That is 0.64 to 2.1 times what the curves say, mostly within a third |

**This is the least certain part,** because the pedal's LEDs get 0.28 to 1.35 mA, mostly below the lowest measurement that we found. It sets how far the sweep goes.
The sensors in one pedal differ from each other too; ours are alike.

### The sweep

| Place | LEDs, slow sweep | A sensor and its 100 k | A stage turns by a quarter at |
|---|---|---|---|
| 1 and 2, wide | 0.28 to 1.35 mA | 59 to 13 k | 268 to 1206 Hz, 4.5 times |
| 3 and 4, narrow | 0.62 to 1.18 mA | 29 to 15 k | 542 to 1071 Hz, 2.0 times |

SPEED goes from 0.095 to 8.15 turns a second. At the fastest the wide sweep goes further, 248 to 1305 Hz: the op-amp takes its time to turn round, and the sensors follow the light nearly at once.

### What the sources leave open

- **How far an op-amp goes.** Both lists of figures have +5 dB as the most that may go in. Read as dBV that is 2.5 V at the peak, and behind the first op-amp 3.8 V, 0.7 V short of its supply's ends. Ours stops 2 V short, from 1.7 V at the jack, 3.4 dB less. Dunlop's manual doesn't say which dB; as dBu it would be 1.95 V, 1.2 dB above ours.
  The TL022's sheet has only ±15 V, where it comes to 2 V from the ends with 10 k on it, and says nothing of 9 V. A TL072 comes closer to its ends on 9 V than on 30, [1 V against 1.5](phase-mx75.md#what-the-sources-leave-open), so a TL022 may too. And neither list says how bent a sound may be there. So ours may bend loud sounds too early.
- **Where CENTER stands.** Effects Database has 1.6 mA for the whole pedal. By ngspice, with 0.13 mA for each op-amp package, ours takes 2.1 mA with the trimmer at 0.3, 1.8 at 0.5 and 1.7 at 0.7. That is weak evidence for a dimmer light: at 0.5 a stage would turn by a quarter at about 190 to 740 Hz, not 268 to 1206. One figure that doesn't say how it was measured doesn't decide it.
- **Feedback that sings.** The building instructions say that in some cases the pedal oscillates in the places with feedback, and give a 29.4 k for the 15 k (R1) as the cure. Ours has 15 k and never does: by the values on the drawing what goes round comes back at two thirds.

## Decisions

| Question | Choice | Why |
|---|---|---|
| What INTENSITY shows | 1 to 4, as the building instructions number them | the original's own plate has a knob with four places |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions) |
| Half the supply | a steady source | its own capacitor makes at most 0.06 dB outside the notches |
| The slow wave that the op-amps' input current makes through the moving sensors, the hiss, the sensors' spread | left out | some millivolts that no source gives; nobody has measured a set |
| Mono or stereo? | two sound paths, one sweep | a wide sound stays wide |
| A lamp | ours | the originals got one about 1981; ours needs to show its state |

## What was checked

By the tests in `crates/synth-dsp/src/fx/hundred_tests.rs`, `led_cell.rs` and `parts.rs`, `scripts/phase100_circuit.py` and `plugins/phasemx76/checks.sh`:

- **The sound path against ngspice,** a simulator that shares no code with ours, from a netlist that was typed from the drawing before the lists of parts were: with the sensors at 1, 10 and 100 k, with and without feedback, at six pitches from 30 Hz to 8 kHz, a small sound is as loud within 0.08 dB, or in a notch within 1 % of what went in. At the plug-in's own rate the top notch lies about half a percent lower. Tones at full scale agree within 1 %. At twice that, where op-amps are at their ends, the tone is within 2 % of what went in and the louder harmonics within 2 dB: the formulas leave out the 100 Ω of an op-amp's output.
- **The list of parts against that netlist,** both in ngspice: at most 0.02 dB apart, and 0.3 in a notch of 24 dB.
- **The formulas against the circuit solver,** which has only the list of parts, with the light moving and the feedback going on and off: within 0.06 % until an op-amp comes to its end.
- **The sweep against ngspice,** at both ends and the middle of SPEED, wide and narrow: the speed is within 0.5 %, and the LEDs' current at eight moments of a turn too.
- **The whole effect's sweep** as a host's samples go by, at 8 to 192 kHz: it turns as often as SPEED says, within 0.2 %, and the light moves a little with every sample, not in steps.
- **Singing:** with the sensors at 25 places from 1 k to 1 M and feedback on, every sound dies away.
- **Folding,** a tone at full scale without feedback: nothing above -150 dB. With feedback, from a third of full scale an op-amp can come to its end, and then a tone of 5 kHz on a peak brings back -58 dB, one of 1 kHz -84.
- **What could throw it off:** noise far over full scale with the knobs jumping, at 8, 48 and 384 kHz. Every sample was solved.
- **Sample rates:** as loud within 0.02 dB at 44.1 to 192 kHz.
- **Loudness** with pink noise: 1.1 dB quieter than what comes in at 1 and 3, 1.8 dB louder at 2 and 4.
- **Cost,** in percent of one core of an M5 Pro, on a busy Mac:

  | Host's rate | INTENSITY at 1 or 3, whatever plays | At 2 or 4, a chord | White noise at 2 or 4 |
  |---|---|---|---|
  | 48 kHz | 4.3 | 7 | 7 to 9 |
  | 96 kHz | 4.3 | 7 | 7 to 8 |
  | 192 kHz | 4.0 | 7 | 7 to 8 |
  | 384 kHz | 7.8 | 14 | 14 to 15 |

  Silence costs as much as a chord until it rests.

- **Rests:** two seconds after the sound ends the sound path is no longer worked out, and only the sweep goes on. What comes after is the same within 0.001 mV as without the rest.
- **Left and right:** with a sound of its own each side plays as it does alone.

**What this doesn't show:** nobody has heard it or tried it in Logic. It isn't compared with a real one: no recording was found that has its dry sound and may be used. EGFxSet's phaser is a Phase 45, and ToneTwist has none.
