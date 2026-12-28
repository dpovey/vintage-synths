# Graft-26: a synth built from the others' parts

For whoever adds a part, a slot or cables. [Interactive diagram](modular-flow.html) of the signal's path (download it and
open it in a browser). How to play it is in the [README](../README.md#graft-26).

## Decision

Each voice has fixed slots. In each slot you choose which synth's part to use, and a six-row matrix adds the routings
the slots don't have.

| Option | For | Against | Verdict |
|---|---|---|---|
| **Slots, and a matrix** | every patch makes a sound; the panel stays readable; parameters are a fixed list, as hosts need | one signal path | chosen |
| Free cables | any path | needs a cable editor, and patches that save a graph; the parts have to exist first | later, on the same parts |
| Whole voices of the other synths, layered | least new code | mixes synths, not their parts | rejected |

## Slots and their parts

| Slot | Parts, in the order of their numbers |
|---|---|
| Oscillator 1, oscillator 2 | Mono-82, Poly-78, Mono-70, Poly-82, Duo-78, Quad-78, Digi-83 (two operators, one modulating the other), String-74 (a key's gate on a divided clock), Table-82 (six of its wavetables) |
| High-pass | off, Poly-82 (four positions), Duo-78, both after the filter; Quad-78, before it; Mono-78 and Mono-78 Late, before it, with a resonance |
| Filter | Mono-70 (transistor ladder), Mono-82 (OTA stages, some bass given back), Poly-78 (OTA stages; also the filter of Poly-82 and Quad-78), Duo-78 (integrator cascade), Octa-80 (two-pole state-variable), Bass-81 (diode ladder, with little resonance below about 500 Hz), Mono-78 (two-pole Sallen-Key, diodes in the signal), Mono-78 Late (the same with buffers, diodes in the feedback), Twin-77 (a resonant high-pass, then a resonant low-pass, both state-variable) |
| Envelope 1, envelope 2 | Mono-82 (also Poly-78's and Duo-78's), Mono-70, Poly-82, Duo-78's attack-release |
| LFO | Mono-82, Poly-78, Poly-82, Duo-78, Quad-78 |
| Sample and hold | Duo-78, Quad-78 |
| Ring modulator | off, Twin-77 (a sine with an envelope for its speed) |
| Amplifier | Poly-78 (clean), Quad-78 (overloads) |
| Chorus | off, Poly-82, Quad-78, String-74 (its ensemble), Twin-77 (chorus or tremolo, at one speed each) |

- **The mixer** is ours. Its ring modulator is Duo-78's, and always takes both oscillators' pulses. It clips softly at four times one
  oscillator's full level, because everything turned up would drive a filter far beyond what it does in its own synth.
- **No duplicates:** where two synths share a block and its settings, the part is listed once and its plate names one of them. Quad-78's
  envelope is left out too: it differs from Mono-82's by less than 2 %. Octa-80's four-pole is Poly-78's filter with its resonance stopped short of
  ringing. Its oscillators have Duo-78's two waves, and its envelopes are ADSRs like Mono-82's with other times, so they aren't listed.
- **Quad-78's pulse** has four widths on its own panel; here the width is continuous.
- **Unison, glide and the effects** are the shared ones.

## Rules that keep saved patches working

- **A part's number is its place in its list, and lists only grow at the end.** A test holds the ids in order. The same goes
  for waves, matrix sources and matrix destinations.
- **A slot has one set of parameters for all its parts.** Changing the filter keeps the cutoff, in Hz, and the resonance. A
  control that the chosen part lacks keeps its value but is not drawn.
- **A wave the part lacks** becomes its nearest one, and the panel shows the one you hear. Change back and the old one returns.
- **A new part that needs a new control** gets a new parameter after the existing ones. Old patches then have it at its
  default. There are 109 parameters and 25 for the effects; `synth-surface` holds 256 (`MAX_PARAMS`).

## Digi-83's operators as an oscillator

A pair fits where six operators would need too many controls. It has the chip's envelope steps and range of index, but clean
sines instead of its rounded tables, because other oscillators don't have that grain either. Its phase and its index's envelope restart
when a silent voice starts; a voice that still sounds keeps its phase, which avoids a click.

## Table-82's wavetables as an oscillator

The tables are waves of the part, and the pulse's width is the place in the table, so the width's LFO and the matrix move it without a new parameter. It
always sounds as Table-82's ORIGINAL, at the hardware's own clock. A table outside these six needs a new wave at the end of the list.

## Twin-77's filter as one part

Its halves belong together: one envelope moves both, the high-pass 0.47 times as far. So the pair is one part of the filter slot, with a
cutoff and resonance more (`pair_freq`, `pair_res`), and the high-pass slot stays free. A filter with a high-pass inside answers
`Filter::next_pair`; the others ignore what it adds.

## String-74's divider as an oscillator

Its voices must share a phase, so the phase isn't the part's. `Graft` runs one `Divider` for each of the two oscillator slots, and each voice's part is
told where that stands for its key (`Note::clock`). What all voices share tunes the clock itself: TUNE, the bender, pitch, fine and the LFO. What one
voice does alone, a glide or a row of the matrix, the part adds to the phase, and octaves then keep their distance but no longer line
up until the next key. Two String-74 oscillators at one pitch add up; FINE spreads them. Three things differ from the original:

- In Unison each voice starts at its own phase, because eight equal waves would only be louder.
- DRIFT is left out, as the original can't drift against itself.
- The registers' fixed filters are left out: the filter slot does their work.

## Two ring modulators

The mixer's knob is Duo-78's, inside each voice, before the filter. Twin-77's has a slot of its own because it works elsewhere: one for all voices,
between their sum and the amplifier, as in its synth. Its envelope starts with the first key of a phrase. The matrix belongs to each voice, so it
can't reach this slot.

## Changing a part while it plays

Every voice has all the parts from the start, so a change allocates nothing.

- **Sound parts** run side by side for 10 ms while one fades into the other. A change made during a fade waits for its end.
- **Envelopes** hand over their level and their stage instead: fading between two would dip.
- **The LFO and sample-and-hold** also fade over 10 ms, so a modulated pitch glides to its new place.

## Where things live

- `synth-dsp` keeps the blocks, which know no synth. Five formulas were inside plug-ins and moved there: Mono-70's wave
  shapes, Duo-78's cutoff ceiling, Poly-82's clock-divided pitch and LFO delay, and Quad-78's overload and LFO fade. A
  test in each of the four plug-ins holds a rendering from before the move.
- `synth-parts` has a trait for each kind of part, and in `lists.rs` one line for each part: its id, the synth it came
  from, what it can do, and how to make it. This is the only crate that knows both.
- `plugins/graft26` has the voice, the matrix, the parameters and the panel.
- `synth-panel` draws a section only for some settings of a parameter (`Section::when`), and has the look `RACK`, in which each
  module has the face of the synth its part came from.

## To add a part

1. Put the block in `synth-dsp`, with its own tests.
2. In `synth-parts`, implement the trait for it and add its line at the end of the list.
3. In `plugins/graft26`, add its face: which controls it has.

The tests then play it with every filter, check its level and swap it while it sounds.

## How cables can follow

- **The fixed connections become cables that are plugged in already.** The voice computes its slots one sample at a time in one
  order, and anything that feeds back arrives a sample late. Reordering the slots changes nothing else.
- **A patch without cables keeps its fixed connections**, so patches made now sound the same.
- **Mono-78 has them already:** its [cable note](cables.md#what-graft-26-could-reuse) says which parts of the code carry over.
- **Some modules are not in the voice.** The LFO, the ring modulator, the amplifier and the chorus are one for all voices, and each oscillator slot's String-74
  clock is too. A cable from one of them into a voice reaches all eight; one the other way has to say which voice it takes, or take their sum. A
  pitch jack on a String-74 oscillator reaches one voice and not the clock.
- **Matrix sources and destinations are the jacks**, already numbered. Cables need more of them (the filter's output, for
  one) and storage for a list of pairs, which nih-plug can save beside the parameters. Hosts can't automate it.

## What it costs

Every slot is reached through a function pointer once a sample, twice for what runs oversampled. The heaviest
combination takes about 12 % of one core with eight voices ([findings](findings.md), F-203).
