# Phase-Mx74: how it is made

An effect plug-in based on the MXR Phase 90: four stages that turn the sound's phase, swept by one slow oscillator. How to use it is in the [manual](../plugins/phasemx74/README.md).
The name: Mx for MXR, 74 for the year that the company sold its first ones. Diagram: [phase-mx74-flow.html](phase-mx74-flow.html); select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| General Guitar Gadgets' [redraw](https://generalguitargadgets.com/pdf/ggg_p90_sc.pdf), with a page on the first, "script" version | every part's value, and volts at rest of a prototype |
| Madbean's [NomNom](https://madbeanpedals.com/projects/_folders/StandardSeries/pdf/NomNom.pdf), a clone with a parts list | the same circuit, typed by someone else, and volts measured on a finished one |
| ElectroSmash, [Phase 90 analysis](http://web.archive.org/web/20240118234102/https://www.electrosmash.com/mxr-phase90) | what each part does, how the two versions differ, how the trimmer is set |
| Eichas, Fink, Holters and Zölzer, [Physical Modeling of the MXR Phase 90 Guitar Effect Pedal](https://dafx14.fau.de/papers/dafx14_felix_eichas_physical_modeling_of_the_.pdf), DAFx-14: "the paper" | 225 measured points of one of the clone's transistors (figure 5), and how its notches move (figure 8) |
| Central Semiconductor's data sheet of the 2N5952 | how far these transistors differ |
| Erik Hansen, [Phase 90 differences](https://web.archive.org/web/20071201084116/http://www.erikhansen.net/?page_id=32), photos of original boards | what the first board, an early block-logo unit and later boards have |
| R.G. Keen's trace, at geofex.com; and a [Rev D board](https://www.freestompboxes.org/viewtopic.php?t=2636) described by its owner | how other originals differ |

The paper's points were read off the drawing in its file.

## The circuit

The sound path and the oscillator are solved part by part by [the circuit solver](circuit-solver.md): [`ninety_circuit.rs`](../crates/synth-dsp/src/fx/ninety_circuit.rs) at double the host's rate, [`ninety_oscillator.rs`](../crates/synth-dsp/src/fx/ninety_oscillator.rs) about 3000 times a second, with straight lines between.

| Part | Values | Ours |
|---|---|---|
| Input | 10 k, 10 nF, 470 k to half the supply, and a chip that copies the sound | the circuit; the chip is ideal but for where it stops, 1 and 8 V |
| Four stages, all alike | 10 k and 10 k round a chip; 47 nF against a transistor used as a resistor, with 22 k beside it | the circuit, with ideal chips |
| BLOCK | 24 k from the last stage's output to the second stage's input, and 24 k for the 22 | the same, on a switch |
| Mixer | 150 k from the first chip and 150 k from the last stage into a 2N4125 with 150 k and 56 k, then 47 nF | the circuit |
| Half the supply | 10 k from 9 V to a 5.1 V zener diode with 10 µF | 4.32 V behind 443 Ω |
| Oscillator | a chip with 470 k and 150 k, 150 k and 10 nF; it fills and empties 15 µF through a resistor and the 500 k pot. The resistor is 10 k as SCRIPT and 4.7 k as BLOCK | the circuit, with a slower chip than a 741 that is still far quicker than what is round it |
| Gates | 3.9 M from that capacitor, 1 M from a 250 k trimmer, 47 nF | the circuit |

**Why it has two notches:** a stage passes every pitch as loud as it came, and turns the high ones over. Four in a row turn some pitch by half a turn, and another by one and a half. Mixed with the sound as it came, those two cancel. The transistors' resistance moves both together, always a factor of 5.8 apart.
BLOCK's feedback makes a peak of 9 dB between them, and leaves the upper notch only 10 dB deep.

**The sweep isn't a triangle or a sine.** The capacitor fills through a resistor, so its sides bend; and the 47 nF at the gates, with a time of 38 ms, holds back a fast sweep and rounds it. The gates move by 0.34 V at the slowest speed and 0.22 at SCRIPT's fastest, 0.15 at BLOCK's:

| SPEED | Lower notch | Upper notch |
|---|---|---|
| 0.13 Hz | 138 Hz to 1.3 kHz | 0.80 to 7.6 kHz |
| 1.2 Hz | 164 Hz to 1.3 kHz | 0.96 to 7.4 kHz |
| 5.4 Hz, SCRIPT's fastest | 350 Hz to 1.1 kHz | 2.0 to 6.3 kHz |

That is SCRIPT; BLOCK's upper notch is about a sixth lower.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| The resistor beside each transistor | the redraw of the script board: 22 k. ElectroSmash and later boards: 24 k. The NomNom: 27 k and a pot | 22 k as SCRIPT, 24 k as BLOCK | each from a drawing of that version. It moves the lowest notch by 4 % |
| Half the supply | the NomNom, built: 4.32 V. The redraw's prototype: 4.4. Keen writes 3. ElectroSmash and the paper: about 5, the zener's printed voltage | 4.32 V | measured on a finished one; a 5.1 V zener at 0.5 mA, a fortieth of its test current, falls short |
| How firm that is | no source says. A 5.1 V zener gives way by about 0.2 V for each factor e in current | 443 Ω | it doesn't move the notches, and leaves them 45 dB deep or more |
| The oscillator's resistor, which sets the fastest speed | the redraw: 4.7 k, 10 turns a second. Hansen's photo of a script board: 10 k beside the oscillator's 10 nF, and 4.7 k nowhere. His early block-logo board: 4.7 k in the same place. Keen and ElectroSmash: none, and ElectroSmash's pot is 470 k | 10 k as SCRIPT, 5.4 turns; 4.7 k as BLOCK, 10 | the colours are plain on both photos, and Hansen lists it as a change. It is one board of each, and what the resistor is soldered to can't be seen. The paper's clone made about 5 at its fastest |
| The oscillator's capacitor | the redraw and ElectroSmash's drawing of the oscillator: 15 µF. Keen, and Hansen's count of two 10 µF: 10 | 15 µF | two drawings have it (ElectroSmash's has 15 µF at the zener too), and the print on Hansen's photo can't be read. With 10 µF it would turn 1.4 to 1.5 times as fast |
| What takes the sweep to the gates | the redraw: 3.9 M from the oscillator, 1 M from a 250 k trimmer. Keen: 3.3 M. The Rev D board: 2.2 M, 470 k, and a 25 k trimmer between 12 k and 7.5 k | the redraw's | it is the drawing of the first board, and ElectroSmash has the same |
| Which BLOCK? | Hansen's early one: the first board with 24 k in the stages, 24 k of feedback and 4.7 k in the oscillator. His next one: dual chips and other resistors. Rev D: also 10 k in series with the output | the early one | the only one that the sources give whole |
| Which chips? | script: 741s. Later: TL062s | ideal in the stages, stops of a 741 at the input and in the oscillator | with 741s everywhere the notches move by at most 2 %, and tones up to 1 V keep their harmonics within 0.4 dB |

### The transistors

**They are the sound of this pedal, and no two are alike.** Ours follow the square law that SPICE uses, fitted to the paper's transistor: 1.21 mA for a volt squared, shut at 2.18 V, which makes 5.8 mA with gate and source together. The data sheet allows 4 to 8 mA and 1.3 to 3.5 V.
The fit takes the points within 0.6 V of the source, where the stages work, and is 0.013 mA rms off them. Over all 225 points the same law gives 0.97 mA and 2.36 V, and is 0.07 mA off.

**What the law leaves out:** a real one doesn't shut at a point. The measured one still conducts 0.044 mS at 2.34 V, where ours has been shut for 0.15 V. So a real sweep's lowest end is rounder than ours, and ours probably bends sounds more there.

What one step either way does, SCRIPT at the slowest speed, with the trimmer set anew for other transistors:

| Changed | Lower notch | Upper notch |
|---|---|---|
| nothing | 138 Hz to 1.31 kHz | 0.80 to 7.6 kHz |
| shut by 1.3 or 3.5 V, not 2.18 | the same | the same |
| 0.8 mA for a volt squared, not 1.21 | 112 to 888 Hz | 0.66 to 5.2 kHz |
| 1.6 mA | 162 Hz to 1.71 kHz | 0.94 to 10.0 kHz |
| four that differ by 25 mV from one to the next | 118 Hz to 1.30 kHz | 0.84 to 7.6 kHz |
| four that differ by 100 mV | 121 Hz to 1.21 kHz | 1.37 to 7.5 kHz |
| the trimmer 20 mV lower | 69 Hz to 1.24 kHz | 0.41 to 7.2 kHz |
| the trimmer 20 mV higher | 206 Hz to 1.38 kHz | 1.20 to 8.0 kHz |
| the oscillator's chip stops at 0.5 and 8.5 V, not 1 and 8, with the trimmer as it is | 64 Hz to 1.39 kHz | 0.37 to 8.1 kHz |
| it stops at 1.5 and 7.5 V | 223 Hz to 1.22 kHz | 1.30 to 7.1 kHz |

So the volts that shut them don't matter once the trimmer is set, what they conduct for a volt squared scales the range, and four that differ among themselves still give two notches, in other places.

**The trimmer** has no right setting on any drawing. Builders set it for the deepest and most even sweep: as low as it goes without the transistors staying shut. Ours leaves them 0.02 V from there at the slowest speed. The upper notch then starts at 0.80 kHz, about where the paper's figure 8 seems to have it, 0.75. Its highest is about 3.4 kHz there and 7.6 in ours: the clone has another network at the gates, so this can't settle which is right for an original.

**Loud sounds bend, and that is the circuit.** The transistors are resistors only for a tenth of a volt or so. A tone of 200 Hz at 0.5 V, near the lowest point of the sweep, comes out with its second harmonic 15 dB below it as SCRIPT and 10 as BLOCK; with the gates 0.15 V higher, one at 0.3 V has it 45 below.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Two versions in one? | yes, a switch | they differ in six resistors |
| The Phase 45 on the same switch? | no | its input amplifies, its transistors are fed back, its oscillator hangs on other volts, and its mixer is two resistors. It is a pedal of its own, [Phase-Mx75](phase-mx75.md) |
| The tick | left out | each time the oscillator turns round, its chip pulls at half the supply. ngspice has it at about 4 mV at the output, 48 dB below full scale, if it turns in 5 ms |
| Mono or stereo? | two circuits, one oscillator | a wide sound stays wide |
| How fine are the steps? | 2 a sample | with a full-scale tone, [little folds back](#what-was-checked) |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions) |
| A lamp, and the version's switch | ours | the originals had neither; ours needs to show its state |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

## What was checked

By the tests in `crates/synth-dsp/src/fx/ninety_tests.rs`, `scripts/phase_circuit.py` and `plugins/phasemx74/checks.sh`:

- **The sound path against ngspice,** a simulator that shares no code with ours, from a netlist typed separately: both versions, with the gates 0.02 and 0.15 V above what shuts the transistors. At six pitches from 30 Hz to 8 kHz the loudness of a small sound agrees within 0.03 dB. In 24 tones of 0.1 to 2 V the tone agrees within 0.13 %, and harmonics louder than -60 dB within 0.1 dB.
  Both have ideal chips there; the table above says what a 741's limits change.
- **The oscillator against ngspice,** at six settings of the pot: its speed within 0.05 %, its volts within 1.4 mV. The knob gives the speed it shows within 0.1 %.
- **At rest,** ngspice has 4.32, 3.75 and 2.56 V at half the supply and at the mixer's base and collector. A builder measured 4.32, 3.77 and 2.65 with a supply of 9.24 V.
- **Folding,** at full scale and 48 kHz: what comes back is 78 dB below a tone of 1.1 kHz, 73 below 3.1 kHz, 59 below 5 kHz and 48 below 9 kHz.
- **Clicks:** none when the version is switched, at the fastest speed and in silence. The sweep goes on from where it is: its volts never move further in one step than they do without the switch.
- **What could throw it off:** noise far over full scale with the knobs jumping. Every sample was solved.
- **Sample rates:** as loud within 0.04 dB at 44.1 to 192 kHz.
- **Loudness** with pink noise: SCRIPT 1.1 dB louder than what comes in, BLOCK 1.6.
- **Cost:** 4.0 to 5.4 % of one core of an M5 Pro for a chord in stereo, 8.0 to 9.0 % for white noise at full scale, 0.15 % at rest. Other work was running; at the busiest it was 6.1 and 10.4 %.
- **Rests:** about 0.1 s after the sound ends the sound path is no longer worked out, and only the oscillator goes on, for about 0.1 % of a core. Notes of 0.2 s with silence between them are the same within -66 dB as when a hiss keeps everything running.

**What this doesn't show:** nobody has heard it, tried it in Logic or compared it with a recording of a real one. [EGFxSet](https://egfxset.github.io/)'s phaser is a Phase 45, and serves [Phase-Mx75](phase-mx75.md#against-recordings-of-a-real-one). The two versions, the trimmer and one clone's transistor are choices within what the sources allow, not one unit measured as a whole.
