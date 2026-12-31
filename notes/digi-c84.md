# Digi-C84: how it is made

A synth based on the Casio CZ-101 of 1984, which makes its sounds by phase distortion. How to use it is in the [manual](../plugins/digic84/README.md). The name: C for Casio, 84 for the year.
Diagram: [digi-c84-flow.html](digi-c84-flow.html); select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| Casio, [service notes for the CZ-101 and CZ-1000](https://archive.org/details/synthmanual-casio-cz-101-and-cz-1000-service-notes) | the circuit from the sound chip to the line out |
| Casio, [owner's manual](https://archive.org/details/synthmanual-casio-cz-101-owners-manual) | what each setting does, and the sounds a new one starts from |
| MAME, [`upd933.cpp`](https://github.com/mamedev/mame/blob/master/src/devices/sound/upd933.cpp) by Devin Acker, BSD-3-Clause | the sound chip, NEC's µPD933, as its author measured it |
| ajxs, [disassembly of the CZ-101's program](https://github.com/ajxs/casio_cz101_rom_disassembly), without a licence | what the processor does with a key, an envelope's step, a sound file. Read for behaviour; no code or table is copied |
| Michael Rickard, [recordings of a CZ-1](https://www.kasploosh.com/cz/11800-spelunking/), 2007 | every wave, window and modulation of a later synth with the same chip |
| pfister, [16 recordings of a CZ-101](https://files.scene.org/view/mirrors/flerp/.2/Music/Sample/cz-101.txt), 1997 | an 8-bit look at one unit's line out |

## How it makes a sound

A line reads a cosine from a table. At a warp of 0 it does so evenly, which is a sine. With more warp it hurries through one part of the cycle and lingers in the rest, and the wave leans towards a saw, a square or a pulse. For a resonance it reads the cosine
up to 16 times in a cycle while a window fades it out, so a peak of harmonics moves up with the warp, as under a resonant filter.

The chip is [`phase_distortion.rs`](../crates/synth-dsp/src/phase_distortion.rs), the processor's part is [`voice.rs`](../plugins/digic84/src/voice.rs), the output is [`output.rs`](../plugins/digic84/src/output.rs) and the files are [`sysex.rs`](../plugins/digic84/src/sysex.rs).
All of it is our own code. MAME's model, with three of its waves changed as below, was built beside it and run with the same eight random programs of commands. Both give the same bits, and the tests keep a digest of each.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| What do the resonance, the pulse and the double pulse look like? | MAME's model, and the CZ-1's recordings | the recordings | [three waves](#three-waves-that-the-recordings-correct) |
| How is it tuned? | MAME's chip, from its clock: A = 442 Hz. The CZ-1's recordings: 220.9 Hz for the A below, which is 441.8 | 440 Hz, with TUNE at 0 | the other synths here are at 440. TUNE at +8 cents is the original |
| Does the output lose bits? | service notes: a 12-bit converter whose steps grow with the level, in five ranges. MAME leaves it out | as the service notes | MAME models the chip, not the synth |
| How deep and fast is the vibrato? | a third-party table and the program's own arithmetic differ | the program | it is what runs |
| What do the bits for the line select mean in a file? | descriptions of the format differ | the program | the same |
| Does a wave of the manual's list fall short? | manual: eight waves. Chip: also a silent one and a double pulse, and two windows more | all of them, at the end of each list | the original takes them from a file |

### Three waves that the recordings correct

Rickard recorded each of the 64 pairs of waves on a CZ-1 with each window. The shapes in our code, at the warp that the chip allows for that note, were compared with them, harmonic by harmonic. **Nothing was fitted but the loudness.**
440 of the notes are loud enough to compare:

| dB rms between harmonics | Median | 90 % under | Most |
|---|---|---|---|
| ours | 0.42 | 0.49 | 0.78 |
| with MAME's three waves | 1.45 | 7.0 | 14.1 |

| Wave | MAME | The recordings |
|---|---|---|
| Resonance | goes round 1 + warp/64 times | warp/64 times: 15.3 at this note and not 16.3, so the peak is a harmonic lower. The original's program agrees: it never lets a resonance's warp go under 7, and only this rule gives it a reason, because at 0 the wave would be silent |
| Pulse | at the start of the cycle | in the middle. Alone it sounds the same; under a window, or after another wave, it doesn't |
| Double pulse | half a cosine, then a jump | a quarter of a cosine up and the same back, so half as high |

The double pulse's shape was worked out from its pairs with five known waves, which give the phases that one recording lacks. `scripts/cz_recording.py` repeats the comparison.

**What this can't show:** the CZ-1 is a later synth, with the same chip as far as MAME's authors and the recordings' maker know. All notes are one A, at the highest warp; how the double pulse gets there from 0 is our reading of the shape. Ring and pitch modulation were checked with one recording each:
their depths fit MAME's rules if the lines played at 75 and 83 % of full level, 0.9 dB apart. The noise is random in both and wasn't compared.

### The output

| Part | Values | Ours |
|---|---|---|
| Converter | 12 bits with a divider for 1, 2, 4, 8 or 16 times the step | the same steps; low bits are dropped, because the drawing doesn't say how it rounds |
| Filter | a sealed part marked LPF17K, between two 3.3 k resistors, with 2.2 nF outside | **our own seven-pole ladder** that fits what is known: 17 kHz, 0.06 dB of ripple, 60 dB down from 22.7 kHz, with the 2.2 nF as its first capacitor |
| Follower | a 2SC1740 with 5.1 k, fed through 1 µF, out through 3.3 µF | the circuit, at 0.5 mA; its supply isn't readable in the scan |
| Volume control | no value in the drawing | 10 k, and the model ends here |

**The filter's inside is the one real guess.** It decides what is left between 15 and 23 kHz, and nothing below. The recordings can't settle it: the CZ-1's stop at 20 kHz, where their encoder cuts, and pfister's have 8 bits.

## Decisions

| Question | Choice | Why |
|---|---|---|
| What does CLEAN leave out? | the chip's steps and sample rate, the converter and the filter | as in the other digital synths here. Envelopes and pitch keep the processor's clock, so a patch moves the same |
| Does touch do anything? | no | nor on the original. Bind a control in the host, or use the wheel for vibrato |
| A ninth key, with eight down? | silent | as the original's program does. A key that only the pedal holds makes way |
| Is TONE MIX there? | no | it plays two stored sounds at once, and a panel here holds one. A second layer in the host does the same |
| How do you edit an envelope? | numbers to drag, under a drawing that follows | sixteen numbers and two steps fit on the panel for all six, so nothing is hidden behind a button |
| What do files leave alone? | volume, effects, glide, solo, bend range | the format has no place for them |

## What was checked

By the tests in `phase_distortion.rs` and in the plug-in's crate, `scripts/cz_recording.py`, `scripts/cz_output_circuit.py`, and the check `digic84` in `scripts/check.sh`:

- **The chip:** the same bits as MAME's model with the three waves changed, and within 0.78 dB rms of every recorded note [above](#three-waves-that-the-recordings-correct).
- **The output circuit against ngspice,** a simulator that shares no code with ours, with the parts typed a second time: within 0.1 dB at nine places from 5 Hz to 18 kHz, and within 1 dB at four from there to 30 kHz. At 40 kHz ours is 4 dB lower.
- **The follower** adds little: with 0.5 V in, ngspice has its second harmonic at −57 dB and its third at −79.
- **Images:** what is left at 39 kHz of a 1 kHz tone is at least 75 dB below it.
- **CLEAN and the original's sound** are equally loud within 0.4 dB, and come at the same time to within a sample.
- **Files:** 200 random sounds go into a file and come back the same; broken files are refused.
- **What could throw it off:** 60 patches of random values, with keys and changes at any time. Every sample is a number, and it ends in silence.
- **Cost:** 1.6 % of one core of an M5 Pro for eight keys of one line, 1.7 % for four keys of two lines, also with ring and noise modulation at full volume. With CLEAN on, 1.9 to 2.1 %. At rest, 0.2 %.

**Not done:** nobody has heard it, played it with a real keyboard, or tried it in Logic. No recording of a CZ-101 was good enough to compare the envelopes' times or the noise. [Frankensynth-26](../plugins/frankensynth26/README.md) doesn't have its parts yet.
