# Octa-R81: the plan

A synth based on the Roland Jupiter-8 (1981): eight voices, two oscillators each, two patches at once. Its filter plays from its parts, the first polyphonic one here to do so. Diagram: [octar81-flow.html](octar81-flow.html); select a box for the original beside ours (download it and open it in a browser).

Built so far: the filter, `crates/synth-dsp/src/jet_filter.rs`. The rest is planned.

## Sources

| Source | Gives |
|---|---|
| Roland, [JP-8 service notes](https://el34world.com/charts/Schematics/files/Roland/Roland_jupiter_8_service_maunal.pdf), second edition, December 1982, 60 scanned pages | drawings of every board with values (the voice is on p. 12), how each trimmer is set (p. 27 to 29), the ranges (p. 1) |
| [Legowelt's samples](https://archive.org/details/legowelt-jupiter-8-sample-pack) | by their names finished patches, without settings. Not opened yet |

No recording of a plain wave or a filter sweep has been found. So Octa-R81 can be shown to follow the drawings, but not to match a real unit.

## What plays from its parts

| Section | Original | Ours |
|---|---|---|
| Low-pass | IR3109: four stages with 240 pF, 68 k and 560 Ω | **solved from its parts** with `Steps`, eight voices at once |
| Resonance | BA662 from the fourth stage back to the first, with some of the input so that the bass stays | the same circuit |
| 12 or 24 dB | listens after the second or the fourth stage; resonance goes round all four either way | two outputs of the same circuit |
| High-pass | BA662 with 680 pF, 6 dB an octave | the same circuit |
| Amplifier | BA662 after 100 k and 470 Ω | a formula with the drawing's values: it has no loop, so a solver would give the same |
| Oscillators | two saw cores with 1000 pF, shaped into the other waves | `Vco`, which places each step between samples. A solver at a fixed rate would alias |
| Envelopes | IR3R01 with 0.068 µF; the chip's inside isn't drawn | `Env`, with the times from the notes |

The chips' insides aren't drawn either. Each amplifier in the filter is taken as a plain pair of transistors, and the followers as perfect.

## The filter, measured

By the tests in `crates/synth-dsp/src/jet_filter/tests.rs`, at 96 kHz:

- **Slope:** within 0.2 dB of four equal stages, and of two at the 12 dB output, from half the cutoff to four times it.
- **Drive:** nothing is guessed. One oscillator gives 10 V from top to bottom, and at that level the filter changes by less than 0.05 dB at 100 Hz.
- **Ringing:** by itself from a feedback of 4, within 5 % of the cutoff from 100 Hz to 10 kHz at 4.1. With more it falls, by 18 % at 5.
- **Cost:** eight voices take 6 to 9.5 % of one core of an M5 Pro, measured while the Mac was busy. The formula of Quad-R78 takes 0.8 to 1.5 %. No sample was missed.

## Ranges, from the service notes

| Control | Range | From |
|---|---|---|
| VCF CUTOFF | 25 kHz at 10 (20 kHz before serial 0600); 442 Hz at 4 (at 5 before 0600) with an A held | p. 27, § 14 and 16 |
| VCF RESONANCE | at 10 a knock rings and dies away: **it doesn't ring for ever**, as Quad-R78 does | p. 27, § 17 |
| VCF ENV MOD | 6 octaves | p. 27, § 15 |
| Key follow | 0 to 120 % | p. 1 |
| CROSS MOD | 3 octaves at 5, from a square | § 10 |
| VCO MOD: envelope, LFO | 3 octaves; 1 octave each way | § 8 and 22 |
| Bender | 1 octave each way | § 25-1 |
| Pulse width | down to 30 µs at C2 | § 11 |
| Attack; decay and release | 1 ms to 5 s; 1 ms to 10 s. § 20 sets the longest attack to 6 s | p. 1 |
| LFO | 0.05 to 40 Hz; delay to 4 s | p. 1 |
| Arpeggio; VCO-2 fine tune | 1 to 20 Hz; 50 cents each way | p. 1 |

Frequencies in § 14 and 15 are worked out from the oscilloscope's settings, for a screen ten divisions wide.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Circuit or formula? | the circuit is what plays; no formula version | the synth is new, so no patch changes its sound, and the cost is known |
| Which serial numbers? | the later ones, from 0600 | the notes' later figures and drawings apply, and most of the trimming |
| Which way do sync and cross-modulation go? | VCO-1 restarts VCO-2; VCO-2 moves VCO-1 | the drawing |
| Two patches at once? | yes: whole, split and dual, as Octa-Ob80 | the original's main feature beside its sound, and the code for sharing keys exists |
| A chorus? | none in the synth | the original has none. The effects board has one |
| Velocity? | none by default | the original has none |

## Order of work

Sizes compare the rows with each other.

| Step | What | Size | Done when |
|---|---|---|---|
| 1 | Filter: compare with a simulation that shares no code with it; set RESONANCE 10 from § 17 | S | they agree within 0.5 dB near ringing |
| 2 | Voice: oscillators, sync, cross-modulation, mixer, envelopes, LFO | M | every range above has a test; what folds back is measured with cross-modulation and sync up |
| 3 | Eight voices, unison, solo, split, dual, arpeggio | S | tests as Octa-Ob80's; the whole synth's cost measured |
| 4 | Panel after the original's | M | its owner would find everything |
| 5 | Patches, first the lead of Axel F; manual, picture, app, browser | M | `scripts/check.sh` passes |
| 6 | A [schematic page](schematics.md) of the filter | S | each explanation is checked by calculation |

## Risks

- **Cross-modulation folds back.** It moves an oscillator's pitch by octaves at the speed of sound. If twice the host's rate isn't enough, the oscillators need more, not the filter.
- **The browser.** The solver's cost there isn't measured. If eight voices are too many, the browser version needs fewer.
- **The envelopes' curve** is the least certain part: only the capacitor and the longest and shortest times are known.
- **Near its neighbours.** Quad-R78, Poly-R82 and Octa-Ob80 are close. The patches should show what they can't do: cross-modulation, sync and two oscillators through this filter.
