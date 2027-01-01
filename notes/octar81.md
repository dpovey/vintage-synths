# Octa-R81: how it is made

For whoever changes [Octa-R81](../plugins/octar81/README.md), the synth based on the Roland Jupiter-8 (1981). Its filter plays from its parts, the first polyphonic one here to do so.
Two pages to download and open in a browser: [the way through the synth](octar81-flow.html), with the original beside ours in each box, and [the filter's schematic](octar81-filter-schematic.html), with values to try.

It follows Roland's drawings. It can't be shown to match a real unit: no recording of a plain wave or a filter sweep has been found.

## Sources

| Source | Gives |
|---|---|
| Roland, [JP-8 service notes](https://el34world.com/charts/Schematics/files/Roland/Roland_jupiter_8_service_maunal.pdf), second edition, December 1982, 60 scanned pages | drawings of every board with values (the voice is on p. 12), how each trimmer is set (p. 27 to 29), the ranges (p. 1) |
| [Legowelt's samples](https://archive.org/details/legowelt-jupiter-8-sample-pack) | by their names finished patches, without settings. Not opened |

## What plays from its parts

| Section | Original | Ours |
|---|---|---|
| Low-pass | IR3109: four stages with 240 pF, 68 k and 560 Ω | **solved from its parts** with `Steps`, four voices at a time |
| Resonance | BA662 from the fourth stage back to the first, with a share of the input that gives back some bass | the same circuit |
| 12 or 24 dB | listens after the second or the fourth stage; resonance goes round all four either way | two outputs of the same circuit |
| High-pass | BA662 with 680 pF, 6 dB an octave | the same circuit |
| Amplifier, mixer | BA662s after 100 k and 470 Ω | a formula with the drawing's values: there is no loop, so a solver would give the same |
| Oscillators | two saw cores with 1000 pF, shaped into the other waves | `Vco`, which places each step between samples. A solver at a fixed rate would alias |
| Envelopes | IR3R01 with 0.068 µF; the chip's inside isn't drawn | `Env`, with the times from the notes |

The chips' insides aren't drawn either. Each amplifier in the filter is taken as a plain pair of transistors, and the followers as perfect.

| File | Has |
|---|---|
| `crates/synth-dsp/src/jet_filter.rs` | the filter's parts and circuit |
| `plugins/octar81/src/laws.rs` | what each control does; `scripts/jet_laws.py` works it out |
| `plugins/octar81/src/voice.rs` | the voices, at twice the host's rate |
| `plugins/octar81/src/keys.rs` | who plays which key: whole, split, dual, the four ways to assign, the arpeggio |
| `plugins/octar81/src/drawing.rs` | the schematic page |

## Measured

| What | Result | Evidence |
|---|---|---|
| **Against another simulation** of the same drawing, without shared code | loudest harmonic within 0.04 dB up to 3.95 times round; the others within 0.15 dB, or 0.7 dB with a cutoff of 4 kHz | [F-641](findings.md#octa-r81-based-on-the-roland-jupiter-8) |
| **Slope** | within 0.2 dB of four equal stages, and of two at the 12 dB output | `jet_filter/tests.rs` |
| **Drive** | one oscillator, 10 V from top to bottom, changes the filter by less than 0.05 dB at 100 Hz | the same |
| **What folds back** with cross-modulation and sync | about the same at twice the host's rate as at 16 times | F-644 |
| **Cost** on an M5 Pro, not idle | about 11 % of a core for eight keys held and 5.5 % for a phrase, on a busy Mac; in a browser's engine not measured since its filter goes by written code | F-1025 |

## Ranges

Each has a test in `laws.rs` or `voice/tests.rs`.

| Control | Range | From |
|---|---|---|
| VCF CUTOFF | 36.8 Hz at 0, 442 Hz at 4, 18.35 kHz at 10 | p. 27, § 14 and 16, and the values in the drawings |
| VCF RESONANCE | 3.74 times round at 10: a knock rings and dies away. It would ring by itself from 4 | p. 27, § 17 |
| VCF ENV MOD | 6 octaves | p. 27, § 15 |
| Key follow | about middle C; 100 % at 7.5, 140 % at 10 | the drawings; p. 1 says 0 to 120 % |
| CROSS MOD | 3 octaves at 5, from a square | § 10 |
| VCO MOD: envelope, LFO | 3 octaves; 1 octave each way | § 8 and 22 |
| Bender | 1 octave each way | § 25-1 |
| Pulse width | from half of a cycle down to 3.1 %: 30 µs for the C at 1,047 Hz | § 11 |
| VCO-2 at LOW FREQ | 3 octaves lower | the drawings |
| Attack; decay and release | 1 ms to 6 s; 1 ms to 10 s | § 20, where p. 1 says 5 s; p. 1 |
| LFO | 0.05 to 40 Hz; delay to 4 s | p. 1 |
| Arpeggio; VCO-2 fine tune | 1 to 20 Hz; 50 cents each way | p. 1 |

Frequencies in § 14 and 15 are worked out from the oscilloscope's settings, for a screen ten divisions wide.

## Estimates

The drawings don't settle these, so they are the first to change if a real unit can be measured:

| What | Ours | Basis |
|---|---|---|
| Curve of the attack | a capacitor charging towards 1.58 and stopping at 1 | measured on the same chip in Poly-R82's original |
| LFO on the filter | 1.8 octaves each way | the values around it |
| LFO MOD by hand | 2.2 semitones, 3.4 octaves of cutoff | the values around it |
| LFO on the level | down by 0, 23, 53 and 100 % | the switch's resistors |
| RISE TIME; PORTAMENTO | up to 3 s; up to 2 s an octave | a guess |
| Curve of LFO DELAY | slow, then faster | a guess |
| Tuning of the voices | up to 2.7 cents out, and wandering by half a cent | a guess |
| Noise | 8 V from top to bottom | a guess |

## Decisions

| Question | Choice | Why |
|---|---|---|
| Circuit or formula? | the circuit is what plays; no formula version | the synth is new, so no patch changes its sound, and the cost is known |
| Which serial numbers? | the later ones, from 0600 | the notes' later figures and drawings apply, and most of the trimming |
| Which way do sync and cross-modulation go? | VCO-1 restarts VCO-2; VCO-2 moves VCO-1 | the drawing |
| A chorus? | none in the synth | the original has none. The effects board has one |
| Velocity? | off until a button is pressed | the original has none |
| A part for Frankensynth-26? | none | the chip is Poly-R82's, whose filter is there; the circuit is calculated four voices at a time |

## Limits

- **Cross-modulation with sync** goes round a loop between the two oscillators, which is two samples late. That changes the tone a little.
- **Not yet done:** nobody has played it in Logic, or compared it with a Jupiter-8.
