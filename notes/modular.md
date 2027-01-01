# Frankensynth-26: a synth built from the others' parts

For whoever adds a part, a slot or cables. [Interactive diagram](modular-flow.html) of the signal's path (download it and
open it in a browser). How to play it is in [its manual](../plugins/frankensynth26/README.md).

## Decision

Each voice has fixed slots. In each slot you choose which synth's part to use, and a six-row matrix adds the routings
the slots don't have. [Cables](#cables) replace the connections between the slots.

| Option | For | Against | Verdict |
|---|---|---|---|
| **Slots, and a matrix** | every patch makes a sound; the panel stays readable; parameters are a fixed list, as hosts need | one signal path | chosen |
| Free cables alone | any path | an empty patch is silent | no: [cables](#cables) take the place of the slots' connections, one by one |
| Whole voices of the other synths, layered | least new code | mixes synths, not their parts | rejected |

## Slots and their parts

| Slot | Parts, in the order of their numbers |
|---|---|
| Oscillator 1, oscillator 2 | Mono-R82, Poly-S78, Mono-M70, Poly-R82, Duo-A78, Quad-R78, Digi-Y83 (two operators, one modulating the other), String-A74 (a key's gate on a divided clock), Table-P82 (six of its wavetables), Grid-E71 (a sine that bends, a triangle that leans, a saw and a pulse) |
| High-pass | off, Poly-R82 (four positions), Duo-A78, both after the filter; Quad-R78, before it; Mono-K78 and Mono-K78 Late, before it, with a resonance |
| Filter | Mono-M70 (transistor ladder), Mono-R82 (OTA stages, some bass given back), Poly-S78 (OTA stages; also the filter of Poly-R82 and Quad-R78), Duo-A78 (integrator cascade), Octa-Ob80 (two-pole state-variable), Bass-R81 (diode ladder, with little resonance below about 500 Hz), Mono-K78 (two-pole Sallen-Key, diodes in the signal), Mono-K78 Late (the same with buffers, diodes in the feedback), Twin-Y77 (a resonant high-pass, then a resonant low-pass, both state-variable), Grid-E71 (diode ladder with equal capacitors, which whistles down to the lowest notes) |
| Envelope 1, envelope 2 | Mono-R82 (also Poly-S78's and Duo-A78's), Mono-M70, Poly-R82, Duo-A78's attack-release |
| LFO | Mono-R82, Poly-S78, Poly-R82, Duo-A78, Quad-R78 |
| Sample and hold | Duo-A78, Quad-R78 |
| Ring modulator | off, Twin-Y77 (a sine with an envelope for its speed) |
| Amplifier | Poly-S78 (clean), Quad-R78 (overloads) |
| Chorus | off, Poly-R82, Quad-R78, String-A74 (its ensemble), Twin-Y77 (chorus or tremolo, at one speed each) |

- **The mixer** is ours. Its ring modulator is Duo-A78's, and takes both oscillators' pulses, unless a cable is in RING A or RING B. It clips softly at four times one
  oscillator's full level, because everything turned up would drive a filter far beyond what it does in its own synth.
- **No duplicates:** where two synths share a block and its settings, the part is listed once and its plate names one of them. Quad-R78's
  envelope is left out too: it differs from Poly-R82's by less than 2 %. Octa-Ob80's four-pole is Poly-S78's filter with its resonance stopped short of
  ringing. Its oscillators have Duo-A78's two waves, and its envelopes are ADSRs like Mono-R82's with other times, so they aren't listed.
- **Not every new block fits.** Grid-E71's trapezoid and springs stay out: [why](matrix.md#in-frankensynth-26).
- **Quad-R78's pulse** has four widths on its own panel; here the width is continuous.
- **Unison, glide and the effects** are the shared ones.

## Rules that keep saved patches working

- **A part's number is its place in its list, and lists only grow at the end.** A test holds the ids in order. The same goes
  for waves, matrix sources and matrix destinations.
- **A slot has one set of parameters for all its parts.** Changing the filter keeps the cutoff, in Hz, and the resonance. A
  control that the chosen part lacks keeps its value but is not drawn.
- **A wave the part lacks** becomes its nearest one, and the panel shows the one you hear. Change back and the old one returns.
- **A new part that needs a new control** gets a new parameter after the existing ones. Old patches then have it at its
  default. There are 109 parameters and 25 for the effects; `synth-surface` holds 256 (`MAX_PARAMS`).

## Digi-Y83's operators as an oscillator

A pair fits where six operators would need too many controls. It has the chip's envelope steps and range of index, but clean
sines instead of its rounded tables, because other oscillators don't have that grain either. Its phase and its index's envelope restart
when a silent voice starts; a voice that still sounds keeps its phase, which avoids a click.

## Table-P82's wavetables as an oscillator

The tables are waves of the part, and the pulse's width is the place in the table, so the width's LFO and the matrix move it without a new parameter. It
always sounds as Table-P82's ORIGINAL, at the hardware's own clock. A table outside these six needs a new wave at the end of the list.

## Grid-E71's shapes as an oscillator

The pulse's width is the SHAPE of all its waves, as for Table-P82, so its LFO and the matrix move it. Its waves are Grid-E71's before it played from the VCS3's circuits (F-820): there the triangle leans the other way. The bent sine loses the direct current it has in Grid-E71. Its filter keeps its bass as the resonance rises, unlike the others, so it gets
up to 6 dB softer instead, and its whistle stops at 2.5 times one oscillator's level.

## Twin-Y77's filter as one part

Its halves belong together: one envelope moves both, the high-pass 0.47 times as far. So the pair is one part of the filter slot, with a
cutoff and resonance more (`pair_freq`, `pair_res`), and the high-pass slot stays free. A filter with a high-pass inside answers
`Filter::next_pair`; the others ignore what it adds.

## String-A74's divider as an oscillator

Its voices must share a phase, so the phase isn't the part's. `Frankensynth` runs one `Divider` for each of the two oscillator slots, and each voice's part is
told where that stands for its key (`Note::clock`). What all voices share tunes the clock itself: TUNE, the bender, pitch, fine and the LFO. What one
voice does alone, a glide or a row of the matrix, the part adds to the phase, and octaves then keep their distance but no longer line
up until the next key. Two String-A74 oscillators at one pitch add up; FINE spreads them. Three things differ from the original:

- In Unison each voice starts at its own phase, because eight equal waves would only be louder.
- DRIFT is left out, as the original can't drift against itself.
- The registers' fixed filters are left out: the filter slot does their work.

## Two ring modulators

The mixer's knob is Duo-A78's, inside each voice, before the filter. Twin-Y77's has a slot of its own because it works elsewhere: one for all voices,
between their sum and the amplifier, as in its synth. Its envelope starts with the first key of a phrase. The matrix belongs to each voice, so it
can't reach this slot.

## Changing a part while it plays

Every voice has all the parts from the start, so a change allocates nothing.

- **Sound parts** run side by side for 10 ms while one fades into the other. A change made during a fade waits for its end.
- **Envelopes** hand over their level and their stage instead: fading between two would dip.
- **The LFO and sample-and-hold** also fade over 10 ms, so a modulated pitch glides to its new place.

## Where things live

- `synth-dsp` keeps the blocks, which know no synth. Five formulas were inside plug-ins and moved there: Mono-M70's wave
  shapes, Duo-A78's cutoff ceiling, Poly-R82's clock-divided pitch and LFO delay, and Quad-R78's overload and LFO fade. A
  test in each of the four plug-ins holds a rendering from before the move.
- `synth-parts` has a trait for each kind of part, and in `lists.rs` one line for each part: its id, the synth it came
  from, what it can do, and how to make it. This is the only crate that knows both.
- `plugins/frankensynth26` has the voice, the matrix, the parameters and the panel.
- `synth-panel` draws a section only for some settings of a parameter (`Section::when`), and has the look `RACK`, in which each
  module has the face of the synth its part came from.

## To add a part

**Not to a list that a released plug-in chooses from,** as Frankensynth-26 does from all of them. A host may save a choice, and its automation, as a place between 0 and 1. One
more option moves all the others, and old automation picks another part (F-1735). Its panel test fails then. A new part needs a way that leaves the old parameter as it is,
such as a second parameter, and nobody has built one yet. The steps are for a list that hasn't been released.

1. Put the block in `synth-dsp`, with its own tests.
2. In `synth-parts`, implement the trait for it and add its line at the end of the list. [A filter, step by step](typed-blocks.md#to-add-a-filter).
3. The panel follows from what that line says the part has. Only a control that no other part has is new work, in `plugins/frankensynth26`: its parameter, and its place in `face.rs`.

The tests then play it with every filter, check its level and swap it while it sounds.

## Cables

Below each row of modules is a rail of jacks. **A connection that is there anyway is a cable already plugged in:** putting a plug in an input
takes the place of what comes there from inside, and taking it out brings that back. [Cable note](cables.md): what a jack is, how cables
are saved, and what happens to damaged ones. Those rules and that code are Mono-K78's, already in `synth-surface` and `synth-panel`.

| Option | For | Against | Verdict |
|---|---|---|---|
| **A jack for each connection the slots already have** | every knob keeps its meaning; a patch without cables is unchanged; a cable's effect can be said in one sentence | the modules keep their number and their order | chosen |
| Only the matrix's rows drawn as cables | least work | no new sound: the filter could still not go into an oscillator | rejected |
| Modules added and wired freely | any synth | a new engine and panel; hosts need a fixed list of parameters | not planned |

### The jacks

| Module | Outputs | Inputs, and what each takes the place of |
|---|---|---|
| Oscillator 1, 2 | `osc1`, `sub1`; `osc2`, `sub2` | `key1`, `key2`: the keyboard's pitch. `fm1`, `fm2`: the LFO at PITCH LFO. `pw1`, `pw2`: the LFO at WIDTH LFO. `sync2`: oscillator 1, at SYNC |
| Mixer | `ring`, `noise`, `mix` | `in1`, `in2`, `in_ring`, `in_noise`: what each fader sets the level of. `ring_a`, `ring_b`: the ring modulator's two pulses |
| High-pass | `hpf` | `hpf_in`: the mixer, or the filter for a part that comes after it |
| Filter | `filter` | `filter_in`: the high-pass, or the mixer. `cut_env`, `cut_lfo`, `cut_key`: what ENV 1, LFO and KEY set the amount of |
| Envelope 1 | `env1` | `gate1`: the key. It starts above a quarter and lets go below 0.15 |
| Envelope 2 / Amp | `env2`, `voice` | `vca_in`: the filter, or the high-pass. `vca_add`: nothing; it is added to the first. `vca_cv`: envelope 2 |
| Sample and hold | `held` | `sh_in`: SOURCE. `sh_trig`: TRIGGER. For Duo-A78's; Quad-R78's has its own noise and clock |
| Modulation | | `row1` to `row6`: what FROM says |
| LFO, keys | `lfo`, `key`, `gate`, `velocity`, `wheel`, `pressure` | |
| Ring modulator slot, amplifier, chorus | `voices` (their sum), `rm`, `amp`, `chorus` | `rm_in`, `amp_in`, `chorus_in`: the module before it. `out_in`: the chorus |

- **The knob stays.** A cable into `cut_lfo` moves the cutoff by what LFO is set to; at 0 it does nothing.
- **Sound and control are the same thing.** Every output goes to every input, and a cable in a voice carries both at twice the host's rate. Oscillators
  are about -1 to 1, envelopes 0 to 1, the LFO -1 to 1. The key is 0 at middle C and 1 three octaves up, and `key1` reads it so. The gate rises and falls over 3 ms, so that it can be a level without a click.
- **No level for a cable.** What needs one goes through a mixer fader or a row of the matrix.
- **A slot that is off** lets through what its input gets. A jack that the chosen part has no use for stays where it is and does nothing.
- **The matrix stays.** A row with a cable keeps its destination and its amount. So a cable reaches every destination, also those without a jack.

### Voices and what they share

- **Inside the voices** a cable is there once for each of them: each filter hears its own oscillator.
- **From a shared module into the voices** (`voices`, `rm`, `amp`, `chorus`), all eight get the same signal, both sides added up, one sample of the host late.
- **From a voice into a shared module**, the voices are added up, each through its own amplifier and pan first. Without that, an oscillator would drone on and stop
  with a click.
- **Envelope 2 always ends a voice**, also with a cable in `vca_cv`: a voice fades out over the envelope's last 2 %. So no cable makes a sound without a key.
- **String-A74's clock** is one for all voices. A cable in `key1` or `fm1` moves each voice's phase against it, as a row of the matrix does.
- **The LFO** has no input: it runs before the voices, and nothing in its slot is connected from inside.

### Loops

The modules run in a fixed order: sample and hold, envelopes, oscillators, noise, ring modulator, mixer, high-pass, filter, high-pass, amplifier; then for all voices
together ring modulator, amplifier, chorus. A cable that goes back in that order gives the value from one step before: half a sample of the host inside a voice, a whole one from a
shared module. There it also passes a soft ceiling, four times an oscillator's level in a voice and once around full scale among the shared modules, so a loop with
gain sings and doesn't grow. The voice's amplifier bends softly at its input and output as well while cables are in, for wirings that add up many loud signals. A value that is no finite number becomes 0. Loops among shared modules fade out within a second after the last voice.

### Changes while it plays

Plugging, unplugging and moving a cable fade over 10 ms from the old source to the new one, like a change of part; one made during a fade waits for its end. A part that
puts the high-pass on the other side of the filter moves its connections with it in the same way. `sync2`, `sh_in`, `sh_trig` and `gate1` are read only at moments, so they change at
once. Nothing allocates.

### What stays the same without cables

The voice is compiled twice from one source, with and without cables, and the second has none of this in it. So a patch without cables costs what it did and gives the
same samples.

## What it costs

Every slot is reached through a function pointer once a sample, twice for what runs oversampled. The heaviest
combination takes about 12 % of one core with eight voices ([findings](findings.md), F-203). Cables cost nothing until one is plugged in; with 34 of
them the load about doubles (F-219).
