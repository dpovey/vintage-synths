# Flange-Eh78: how it is made

An effect plug-in based on the Electro-Harmonix Deluxe Electric Mistress: a sound mixed with a copy of itself a few thousandths of a second later, by a delay chip whose clock sweeps. How to use it is in the [manual](../plugins/flangeeh78/README.md).
The name: Eh for Electro-Harmonix, 78 for the year that the Deluxe came out. The first Electric Mistress is from 1976 and has another circuit. Diagram: [flange-eh78-flow.html](flange-eh78-flow.html); select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| Ralf Metzger, [Electric Mistress pages](http://www.metzgerralf.de/elekt/stomp/mistress/): "Metzger" | drawings of the Deluxe's versions; the history; of one real Deluxe V2 the curves with the sweep stopped, the control volts, a curve of the delay by them (read here at five), and a recording beside the clean one |
| the maker's [alignment sheet](http://www.metzgerralf.de/elekt/stomp/mistress/images/nsc/dem_alignment_post_79.jpg) for units shipped after 15 March 1979: "the sheet" | how the trimmers are set: slowest clock, gain at three places, feedback |
| General Guitar Gadgets' [redraw](https://generalguitargadgets.com/pdf/ggg_dmist_sc.pdf) | the same circuit a second time |
| Archer's [data sheet of the SAD1024](https://web.archive.org/web/2012id_/http://www.pmerecords.com/Docs/Archer_SAD-1024_Tech_Data.pdf) | the chip's gain with a load, distortion, loss of treble, fastest clock |

## The circuit

Two parts: [`flange_circuit.rs`](../crates/synth-dsp/src/fx/flange_circuit.rs) has both, and [`bucket.rs`](bucket-brigade.md) has the chip between them.

| Part | What it does | Ours |
|---|---|---|
| Input, a 741 | turns the sound over, and adds what COLOR sends back | the circuit |
| Treble lift, half a 4558 | makes the treble up to twice as loud before the chip, so that less of the chip's hiss is heard after it | the circuit |
| SAD1024 | two rows of 512 stages in step, whose outputs take turns: together one delay of 256 clock periods | [the chip block](bucket-brigade.md) |
| Mixer, half a 4558 | adds dry and delayed, the same way up, and takes the treble down again | the circuit |
| COLOR, 10 k | sends the mix back to the input | the circuit; the pot's wiper is solved for at each step |
| Triangle and RANGE, an LM324 | move the clock's control volts, or hold them at FILTER MATRIX | the same currents, step by step |
| Clock | a current that charges 47 pF, a comparator that empties it, a divider by two | a formula for the delay by the volts: [the clock](#the-clock) |

But for the chip nothing in the sound path bends at the levels it sees, so it is a linear circuit (`Circuit::build`) with ideal amplifiers. ngspice says what real ones would change: with a 741 and 4558s the gain moves by 0.1 dB at most, at 15 kHz.
It runs at double the host's rate up to 48 kHz, and at the host's own above 80.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| The treble lift's capacitor | Metzger's drawing: 500 pF. The redraw: 300 pF. The sheet: "almost x2" at 3 kHz, which 300 pF would give (1.8; 500 gives 2.1) | 500 pF | the drawing and the measured curves are of the same pedal, and with COLOR up the curve fits better, 1.4 dB rms against 2.3 ([`mistress_curves.py`](../scripts/mistress_curves.py)). With COLOR down they are nearly alike, 1.1 and 1.2 |
| The gain trimmer | the sheet: as loud at the chip's output as before it, at 200 Hz | 7.7 k of 10 | set as the sheet says. The measured pedal fits best with the trimmer all the way up |
| The feedback trimmer | the sheet: COLOR up makes 0.7 V from 0.2 V at 400 Hz | 18 k of 100 | the same. The measured pedal fits best at 19 k |
| The slowest clock | the sheet: 35 kHz at FILTER MATRIX with RANGE up | 35 kHz | set as the sheet says |

### The clock

The oscillator goes round up to three million times a second, too fast to be solved beside the sound. So ngspice played it at nine control volts, and ours is a curve through them, `0.905 v − 1.030 + 0.110/v²` in milliseconds, within 0.4 %.
One value is fitted: the comparator is 30 ns late. The trimmer is set by the sheet. Against Metzger's pedal:

| Control volts | 1.7 | 2.5 | 4 | 5.5 | 7 |
|---|---|---|---|---|---|
| ours | 0.55 | 1.25 | 2.60 | 3.95 | 5.31 ms |
| measured | 0.55 | 1.27 | 2.6 | 3.95 | 5.3 ms |

The shortest delay, 0.16 ms at 1.23 V, lies below what he measured. There the clock is at 1.6 MHz, just past the 1.5 MHz that the data sheet allows.

The volts themselves need no fitting. At the slowest, with RANGE up, they go from 1.23 to 9.44 V in 10.5 s and back in 11.7; he measured 1.2 to 9.55 V in 11.3 s and 12.8.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Which Mistress? | the Deluxe of 1979, version 2 | the only one with drawings that agree, the maker's alignment and measurements of one pedal |
| Mono or stereo? | two circuits on one clock | a wide sound stays wide, and a mono one stays in the middle |
| Hiss? | none, though the block can do it | silence would no longer be silent, and the effect would never rest |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions): what a loud pickup gives at its peaks |
| Is there a level knob? | no | the original has none, and it comes out about as loud as it went in |
| RATE's pot | 1 M, 15 % left at the middle | the clone's parts list says that it is a reverse audio pot; how steep nobody says |
| A lamp | shows ON | ours needs to show its state |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

## What was checked

Against ngspice, where the netlist was typed a second time from the drawing and an ideal delay line with the chip's curve stands for the chip (`flange_tests.rs`, `mistress_circuit.py tested`):

| | Ours against ngspice |
|---|---|
| Gain at 50 to 410 Hz, five settings, outside the notches | within 0.02 dB |
| Gain at 1 and 3 kHz, outside the notches | within 0.2 dB |
| Gain in the notches and above 3 kHz | up to 2 dB apart at clocks of 100 kHz and more, and further at 35 kHz, where the chip hardly passes 15 kHz. The chip's own loss, which the ideal line doesn't have |
| Ten tones of 0.3 and 1 V, 110 Hz to 1 kHz: level | within 2 % |
| their third harmonic, 20 to 58 dB below | within 0.1 dB |
| The clock's control volts, slowest to fastest | within 0.01 V and 0.1 % of the speed |

Beside that (`flange_tests.rs`): a microvolt at the input changes the output by about a microvolt; noise far too loud with the knobs jumping stays within bounds at 22 to 192 kHz and leaves nothing behind; what folds back is more than 120 dB below the tone, beside its harmonics; the usual rates agree within 0.01 dB; knobs neither click nor zip; after 3 s it is silent.

As a plug-in at 48 kHz it takes about 2 % of one core of an M5 Pro for a guitar as it opens, 1.8 to 3.7 % at other settings, as much for noise, and 0.2 % at rest (F-1032), on a busy Mac. The chip's part grows with its clock: at 1.5 MHz, where the widest sweep is for a moment, it takes 5 % by itself.

## Against recordings

[`mistress_recording.py`](../scripts/mistress_recording.py) compares a dry and a wet recording and follows the delayed sound as it wanders. The recordings are Metzger's of a real Deluxe V2, a distorted guitar through the pedal and then an amplifier simulation, and EGFxSet's [notes](https://zenodo.org/records/7044411) through a Mooer E-Lady, which is a copy and not this circuit.

| | Real Deluxe V2 | Mooer E-Lady, three notes |
|---|---|---|
| shape of the sweep | a triangle, as ours | a triangle with rounder turns |
| one turn | 4.6 s, with RATE at 9:00 | 2.07, 2.07 and 2.05 s |
| delay | about 0.3 to 4.5 ms, with RANGE at 4:30 | about 0.9 to 6.6 ms, read from the picture |
| the delayed sound against the dry | adds: [below](#dry-and-delayed-add) | not settled |
| ours | adds; 11 s and 0.2 to 7.4 ms with the knobs there | |

**The knobs' positions don't fit.** RANGE nearly all the way up gives that recording only half of the range that the same author measured, and RATE at 9:00 turns 2.4 times as fast as ours. So neither how RATE's pot is graded nor the marks round the knobs are confirmed.

### Dry and delayed add

They come out the same way up, so the notches lie at 1, 3, 5... times the frequency whose half period is the delay. Four things say so:

- **The drawings of versions 1 to 3.** The 741 and half a 4558 turn the sound over before the two paths part, the chip doesn't, and both paths reach the same input of the mixer through 160 k.
- **Metzger's curves,** with the sweep stopped: notches at about 205, 615 and 1025 Hz in version 2, and at odd multiples in version 5 too.
- **The maker's sheet.** With COLOR up, 400 Hz is loudest with RANGE at about 2/3. In the circuit it is loudest at 0.34 and 0.70 if the two add, and at 0.52 and 0.88 if they cancel.
- **The recording, by loudness alone.** A search for a sweep with peaks and notches where adding puts them finds the triangle in the table, and fits it far better there (0.110) than at any other moment (0.006). A search for cancelling finds an unrelated path (0.040). The search is `mistress_recording.py --loudness`, which tells the two apart in made-up flangers too: 0.444 against 0.204 where they add, and 0.402 against 0.078 where they cancel.

In all these recordings, and the Mooer's, the correlation of `mistress_recording.py` is negative along the sweep, as if the delayed sound were upside down. With made-up sweeps its sign is right. Why it isn't here is not known; the bass doesn't bear it out, as at the shortest delay 80 to 150 Hz change by 0.1 dB.

## Not done

- Nobody has heard it beside a real one, and it hasn't been tried in Logic.
- The hiss, the clock's leakage and the amplifiers' own limits are left out.
- Its tone hasn't been compared with a recording.
