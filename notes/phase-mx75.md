# Phase-Mx75: how it is made

An effect plug-in based on the MXR Phase 45: two stages that turn the sound's phase, swept by one slow oscillator. How to use it is in the [manual](../plugins/phasemx75/README.md). Its bigger brother is [Phase-Mx74](phase-mx74.md), whose code for the sweep it shares.
Diagram: [phase-mx75-flow.html](phase-mx75-flow.html); select a box for what the original does and what ours does.

The name: Mx for MXR, 75 for the year that the maker's own reissue, the ['75 Vintage Phase 45](https://www.premierguitar.com/gear/mxr-75-vintage-phase-45-pedal-review), carries. Other sources say that the first were sold late in 1974.

## Sources

| Source | Gives |
|---|---|
| General Guitar Gadgets' [redraw](https://generalguitargadgets.com/pdf/ggg_p45_sc.pdf), with its building instructions | every part's value, and volts at rest of a finished one |
| Madbean's [Smoothie](https://madbeanpedals.com/projects/_folders/1590A/pdf/Smoothie2020.pdf), a clone with a parts list | the same circuit, and volts at rest of another |
| [EGFxSet](https://egfxset.github.io/): Pedroza, Meza-de la Rosa, Roman and others, 2022, CC BY 4.0 | single guitar notes, dry and through a real Phase 45, at one speed |
| Central Semiconductor's data sheet of the 2N5952 | how far these transistors differ |

The two drawings agree on every value of the sound path and the oscillator. No photo of an original board was found to check them against, as there was [for the Phase 90](phase-mx74.md#where-the-sources-differ-and-what-decided), where one resistor turned out to be another.

## The circuit

[The circuit solver](circuit-solver.md) plays the sound path, [`fortyfive_circuit.rs`](../crates/synth-dsp/src/fx/fortyfive_circuit.rs), at double the host's rate. The oscillator runs about 3000 times a second, with straight lines between.

| Part | Values | Ours |
|---|---|---|
| Input | 10 nF, 10 k, 470 k to half the supply; a chip that amplifies 1.5 times, by 10 k and 20 k | the circuit; the chip is ideal but for where it stops, 1 and 8 V |
| Two stages, both alike | 10 k and 10 k round a chip; 47 nF against a 2N5952 used as a resistor | the circuit, with ideal chips |
| Beside each transistor | 10 k and 10 k in a row to half the supply, and 10 nF from their middle to the gate | the circuit |
| Mixer | 10 k from the first chip and 10 k from the last stage, then 47 nF and 150 k | the circuit |
| Half the supply | 10 k from 9 V to a 4.7 V zener diode with 10 µF | 4.0 V behind 388 Ω |
| Oscillator | a chip with 150 k to 9 V, to ground and to its output; 150 k and 10 nF; it fills and empties 10 µF through 7.5 k and the 500 k pot | the circuit, with the chip of the Phase 90's |
| Gates | 3.9 M from that capacitor, 1 M from a 250 k trimmer, 47 nF; 470 k to each gate | the circuit |

**One notch:** a stage passes every pitch as loud as it came, and turns the high ones over. Two in a row turn one pitch by half a turn. Mixed with the sound as it came, that one cancels, by 40 dB or more. The 20 k beside the transistor keeps it from going below 171 Hz, however little the transistor conducts.

**It bends little because of what is beside the transistors.** The gate gets half of what the transistor sees, which cancels the part of its curve that makes the second harmonic. For 200 Hz at 0.3 V, with the gates 0.05 V above what shuts the transistors, ngspice has that harmonic 33 dB below the tone as drawn, and 16 dB if the gates get none of it.

**The sweep** at three settings of SPEED:

| SPEED | The notch |
|---|---|
| 0.14 Hz | 171 Hz to 1.47 kHz |
| 1.8 Hz | 236 Hz to 1.33 kHz |
| 7.8 Hz | 554 Hz to 1.01 kHz |

At the slowest it rises for 55 % of the turn and falls for 45: the 3.9 M to the gates draws from the oscillator's capacitor too.

### What the sources leave open

| Question | The sources | Ours | Why |
|---|---|---|---|
| Half the supply | the redraw's builder: 4.0 V. The Smoothie, built: 3.6 V | 4.0 V | the first has the drawing's 1N5230. The Smoothie's parts list suggests a 1 W type, which falls further short of 4.7 V at half a milliampere. At 3.6 V the sweep is the same once the trimmer is set |
| How firm that is | not said; the two builders' volts give 0.194 V for each factor e in current | 388 Ω | from those two points |
| What the transistors conduct | the data sheet: 4 to 8 mA, shut by 1.3 to 3.5 V | 0.41 mA for a volt squared, shut by 2.18 V | [fitted to recordings](#against-recordings-of-a-real-one). With the 2.18 V, which is the Phase 90 transistor's, it makes 1.9 mA with gate and source together, less than half of the data sheet's least; with 3 V it makes 3.7, still a little less |
| The trimmer | both builders set it by ear, and the Smoothie's until the sweep rises and falls equally long | 0.03 V below what shuts the transistors, at the slowest speed | fitted to the same recordings of one unit of 1980 |
| Which chips | TL072s, or others that fit | stops of a TL072 at the input and in the oscillator, ideal in the stages | with TL072s everywhere tones up to 1.5 V are no different. It stops 1 V from either end of 9 V: figure 5-44 of [TI's data sheet](https://www.ti.com/lit/ds/symlink/tl072.pdf), with 10 k on it. At ±15 V it is 1.5 |

What one step either way does, at the slowest speed:

| Changed | The notch |
|---|---|
| nothing | 171 Hz to 1.47 kHz |
| shut by 1.3 or 3.5 V, not 2.18, with the trimmer set anew | the same |
| 0.33 mA for a volt squared, not 0.41 | 171 Hz to 1.21 kHz |
| 0.75 mA | 171 Hz to 2.55 kHz |
| 1.21 mA, as [the Phase 90's](phase-mx74.md#the-transistors) | 171 Hz to 3.99 kHz |
| the trimmer 20 mV lower | 171 Hz to 1.42 kHz |
| the trimmer 20 mV higher | 171 Hz to 1.53 kHz |
| the trimmer 100 mV higher | 379 Hz to 1.74 kHz |
| two transistors that differ by 25 mV | the same |
| two that differ by 100 mV | 202 Hz to 1.46 kHz |
| the oscillator's chip stops at 1.5 and 7.5 V, not 1 and 8, with the trimmer as it is | 199 Hz to 1.37 kHz |

So the top of the sweep follows the transistors and the bottom stays where the 20 k holds it, unless the trimmer is turned up. If the oscillator's capacitor is 8 µF, not 10, SPEED goes from 0.17 to 9.4 Hz.

## Against recordings of a real one

**At the one speed recorded, the notch's range agrees with a real pedal's: eight notes of EGFxSet are 0.6 to 1.6 dB off.** That pedal was built in the U.S.A. in 1980, so our transistors and trimmer are those of one late unit. It goes round 1.92 times a second.
[`phase45_recording.py`](../scripts/phase45_recording.py) follows each partial of the dry note and of the same note through the pedal, lays all turns over each other, and compares how much is missing at 32 moments of a turn. Where the turns differ from each other by more than 2 dB it leaves the moment out.

- **Fitted, on five notes:** the trimmer and what the transistors conduct, 0.028 V above what shuts them at that speed and 0.41 mA for a volt squared. The oscillator's circuit gives the gates' swing, 0.386 V.
- **Fitted for each comparison:** where in its turn each note starts, how loud it is, and the corner of a high-pass near 330 Hz. It isn't in the circuit, and its cause isn't known. The recorder's input could make it, if that is as low as 5 k: the pedal's last 47 nF has another 5 k in series, from the two mixing resistors.

| Note | Partials, up to | The real one moves by, dB rms | Ours is off by, dB rms |
|---|---|---|---|
| Bridge 6-3 | 3, 296 Hz | 1.5 | 0.64 |
| Neck 5-2 | 3, 373 Hz | 1.3 | 0.68 |
| Neck 6-0 | 3, 248 Hz | 1.3 | 0.68 |
| Bridge 4-5 | 4, 1.8 kHz | 4.0 | 1.64 |
| Middle 3-4 | 4, 2.2 kHz | 3.2 | 1.49 |
| Bridge 5-5, not fitted | 2, 294 Hz | 1.6 | 0.98 |
| Middle 4-2, not fitted | 2, 332 Hz | 1.7 | 0.74 |
| Neck 3-7, not fitted | 3, 2.7 kHz | 1.9 | 0.77 |

A note is its pickup, string and fret. The three that weren't fitted have only two or three partials each that can be followed, so they are a weak test.

**How sure 0.41 mA is:** each time one note is left out, the others give 0.39 to 0.42. With the 1.21 mA of the Phase 90's transistor the first five are 1.1 to 6.9 dB off. Only the product with the gates' swing can be told: a pedal whose oscillator swings further would have a smaller number, and how far it swings hangs on where its chip stops. The recordings don't decide that stop: with 1.5 and 7.5 V, a swing of 0.316 V and 0.50 mA, the five notes are as far off, 0.63, 0.67, 0.69, 1.67 and 1.51 dB. So 1 V rests on the chip's data sheet alone, and it takes the transistors a little further from theirs.

**Checked with our own sound:** the same dry notes through the plug-in, read by the same script, give 0.41 mA and 0.030 V, and 0.21 to 0.40 dB off. So the method finds what is there.

**What it leaves out:** the deepest part of the notch, where the recording's turns differ most, up to 62 % of a note's moments. `fxmatch.py movement` keeps all of them, and has plug-in and recording 3.1 to 4.0 dB apart where the pedal moves by 4.9 to 5.9. The recording's own turns are 3.3 to 4.4 dB apart by the same count.

**How much hangs on those 2 dB:** a fit to the first five notes, and the other three by what it gave, mean dB off by note:

| Turns may differ by | The circuit: five, three | A filter that stands still: five, three |
|---|---|---|
| 1.5 dB | 0.94, 0.74 | 2.15, 1.66 |
| 2 dB, as above | 1.03, 0.83 | 2.40, 1.89 |
| 3 dB | 2.18, 1.57 | 4.34, 2.78 |
| 5 dB | 4.33, 5.60 | 7.19, 7.36 |
| anything | 5.22, 6.54 | 7.33, 7.63 |

The circuit is closer than a still filter at every limit, but from 5 dB on neither is close: the noisy moments then decide.

**What the recordings confirm,** by fitting other circuits the same way (1.03 dB as drawn):

- two stages: four are 2.76 dB off;
- the top of the sweep, by the transistors' 0.41 mA.

**What they can't tell:**

- the stages' capacitors: 33 and 100 nF fit as well as 47 with other transistors, and 22 nF a little better, 0.85 dB;
- the 20 k beside the transistors: without it, the same;
- the sweep's shape and direction: 1.02 dB with the sweep backwards, 1.00 with a cosine;
- other speeds, how far loud sounds bend, and how loud the pedal is: the files' levels were evened out.

All of these are from the drawings alone. `phase45_recording.py --doubts` prints the numbers.

## Decisions

| Question | Choice | Why |
|---|---|---|
| A switch on Phase-Mx74? | no, a plug-in of its own | [another circuit](phase-mx74.md#decisions), though the sweep's code is shared |
| The tick, the hiss | left out | as Phase-Mx74 |
| Mono or stereo? | two circuits, one oscillator | a wide sound stays wide |
| How fine are the steps? | 2 a sample | [little folds back](#what-was-checked) |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions) |
| A lamp | ours | the original had none; ours needs to show its state |

## What was checked

By the tests in `crates/synth-dsp/src/fx/fortyfive_tests.rs`, `scripts/phase45_circuit.py` and `plugins/phasemx75/checks.sh`:

- **The sound path against ngspice,** a simulator that shares no code with ours, from a netlist typed separately, with the gates 0.02, 0.1 and 0.3 V above what shuts the transistors. At six pitches from 30 Hz to 8 kHz the loudness of a small sound agrees within 0.02 dB. In 15 tones of 0.1 to 1 V the tone agrees within 0.02 %, and harmonics louder than -60 dB within 0.1 dB. At 3 V, where the input's chip stops, two tones agree within 0.7 % and their second and third harmonics within 0.6 dB.
- **The oscillator against ngspice,** at five settings of the pot, with a chip there that stops at once: its speed within 0.2 %, its volts within 4.1 mV, the gates' within 0.7. The knob gives the speed it shows within 0.1 %.
- **Folding,** at full scale and 48 kHz: what comes back is 105 dB below a tone of 1.1 kHz, 88 below 3.1 kHz, 79 below 5 kHz and 65 below 9 kHz.
- **What could throw it off:** noise far over full scale with the knob jumping. Every sample was solved.
- **Sample rates:** as loud within 0.01 dB at 44.1 to 192 kHz.
- **Loudness** with pink noise: 0.1 dB quieter than what comes in.
- **Cost:** about 1.5 % of one core of an M5 Pro for a guitar, 2.5 % for white noise at full scale and 0.2 % at rest (F-1033), on a busy Mac.
- **Rests:** about 0.1 s after the sound ends the sound path is no longer worked out, and only the oscillator goes on, for less than 0.1 % of a core. Notes of 0.2 s with silence between them are the same within -47 dB as when a hiss keeps everything running.
- **The speed as heard:** the notch passes a tone of 700 Hz twice a turn, at the slowest and the fastest SPEED.

**What this doesn't show:** nobody has heard it or tried it in Logic.
