# Fuzz-Se73: how it is made

An effect plug-in based on the Shin-ei FY-2, a small Japanese fuzz pedal that was sold as the Companion Fuzz and under other names. How to use it is in the [manual](../plugins/fuzzse73/README.md).
Diagram: [fuzz-se73-flow.html](fuzz-se73-flow.html); select a box for what the original does and what ours does.

The name: Se for Shin-ei, 73 for the one dated pedal that was found: [Tym Guitars' unused one](https://tymguitars.com.au/blogs/blog/nos-shin-ei-companion-fy-2) is stamped 48.10, which is October 1973 by the Japanese calendar. [Wikipedia](https://en.wikipedia.org/wiki/Shin-ei_Companion_FY-2) has it made from the late 1960s to the early 1970s, without a source. The first year on sale wasn't found.

## Sources

| Source | Gives |
|---|---|
| General Guitar Gadgets' [redraw](https://generalguitargadgets.com/pdf/ggg_secf_sc.pdf) and [instructions](https://generalguitargadgets.com/pdf/ggg_secf_instruct.pdf) | every part; the volts of a copy; that the originals have C536 transistors |
| S. Castledine's [redraw](https://elektrotanya.com/shin-ei_fy-2_fuzzmaster_sch.pdf/download.html) of 2002 | the same drawing, older |
| [Fredric Effects](https://www.fredric.co.uk/blog/121-Shin-ei-FY-2-Companion-Fuzz), from an original | both pots are 50 k and linear; it is quieter on than off; FUZZ changes the tone, not how much fuzz there is |
| Tagboard Effects' [layout](https://tagboardeffects.blogspot.com/2014/03/shin-ei-fy-2-companion-fuzz-with-mods.html) | which way FUZZ turns; the change that makes SCOOP |

The maker's own drawing wasn't found. The two redraws have the same layout down to the wires, so the later one was made after the other or both after a third: that they agree on every value is no second witness. All of the circuit rests on one redraw.

## The circuit

It is solved part by part, all in one piece with the guitar: [`scoop_circuit.rs`](../crates/synth-dsp/src/fx/scoop_circuit.rs), by [the circuit solver](circuit-solver.md). Its parts are in [one list](../circuits/fuzzse73/sound.txt).

| Part | Value |
|---|---|
| Into the first base | 47 nF |
| First transistor | collector 22 k to 9 V; 2.2 M and 1 nF from there to the base; emitter at ground |
| To the second base | 47 nF |
| Second transistor | collector 47 k, and 100 k beside 47 nF, to 9 V; 1.2 M from there to the base; emitter at ground |
| FUZZ, 50 k linear | one end from the second collector by 3.3 nF, the wiper from the first by 2.2 nF, the other end to the filter |
| The filter | 1 nF across; 10 k and 15 k in a row beside it, and 100 nF from between them to ground |
| VOLUME | 50 k linear |

**What makes it sound as it does:** the filter takes the middle out, round 1.3 kHz, and with it most of the loudness. With no pickup in the way, 1 kHz comes out 12 dB below 300 Hz and 6 below 5 kHz. Of a tone of 0.1 V the strongest harmonic that is left is 0.02 to 0.04 V: that is the drop in volume that owners complain of.

**The guitar is half of it.** The first transistor's input takes so much current that a pickup's coil loses 10 dB at 1 kHz and 30 at 3 kHz for small sounds, in ngspice against a source with no coil. So PICKUP and LINE are there as on [Fuzz-Da66](fuzz-da66.md#the-guitar), whose guitar this is.

**FUZZ is a tone knob.** It sets how much of the first transistor's sound comes beside the second's. All the way up it adds 6 dB at 1 kHz and 8 at 8 kHz for small sounds, and at 330 Hz it brings the note itself up by 8 dB against its octave for a tone of 0.1 V.

### What isn't known, and how much it matters

| Question | Ours | In ngspice |
|---|---|---|
| The transistors' gain | 200. They are C536 of rank F, by the redraw, and [a maker's sheet](https://radioled.com/image/catalog/pdf/2SC536_WEJ.pdf) gives that rank 160 to 320 at 1 mA | small sounds are 9 dB softer with 40, 3 softer with 100 and 2 louder with 400. Loud tones keep their loudness within 1.5 dB |
| The volts at rest | 3.4 and 0.9 V at the collectors | General Guitar Gadgets' copy has 6.6 and 2.0 at 8.8 V, and with a gain of 40 we get 6.4 and 1.9. So that copy has transistors of a much lower gain, which its builder recommends |
| Which way FUZZ turns | up is the first transistor straight to the filter | only the one layout says so |
| The transistors' own capacitance and Early effect | 3 and 10 pF, none | 0.4 dB at most |

## Decisions

| Question | Choice | Why |
|---|---|---|
| The drop in volume | it comes out 10 dB louder than the circuit | copies add an amplifier for that; a track in a mix needs it as much |
| LINE | 6 dB softer than PICKUP would be | no coil takes the treble off, so bright sounds have far higher peaks: loud pink noise can still go over full scale |
| SCOOP, which puts up to 5 k under the filter's capacitor | added; all the way up is the original | a builders' change that gives the middle back: 16 dB at 1 kHz for small sounds |
| The early one with germanium transistors and no filter | not built | Wikipedia tells of it; no drawing was found |
| How fine are the steps? | 4 a sample at 44.1 and 48 kHz, 2 at 88.2 and 96, 1 above | [the table below](#cost-and-folding) |
| Mono or stereo? | two circuits with the same knobs | a wide sound stays wide |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions) |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

### Cost and folding

Millions of instructions for a second of stereo sound at 48 kHz, the whole plug-in:

| | PICKUP | LINE |
|---|---|---|
| A guitar, lead and chords | 439 to 445 | 502 to 507 |
| White noise at full scale | 792 | 981 |
| Silence | 20 | |

By the plug-ins with as many instructions in [the table of costs](circuit-solver.md#what-it-costs), that is some 4 % of one core of an M5 Pro for a guitar and up to 8 % for noise, worked out from the counts and not timed.

Folding is the loudest tone that isn't in the sound, against the louder of the tone and its octave. At LINE, which is the worst:

| Steps a sample at 48 kHz | In | 442 Hz | 1.1 kHz | 3.1 kHz | 5 kHz |
|---|---|---|---|---|---|
| 2 | 0.1 V | −65 dB | −44 | −42 | −37 |
| | 1 V | −51 | −36 | −30 | −25 |
| **4** | 0.1 V | **−82** | **−61** | **−64** | **−73** |
| | 1 V | **−70** | **−54** | **−49** | **−39** |
| 8 | 0.1 V | −97 | −77 | −78 | −77 |
| | 1 V | −96 | −77 | −66 | −59 |

## What was checked

By the tests in `crates/synth-dsp/src/fx/scoop_tests.rs`, `scripts/scoop_circuit.py` and the checks in `plugins/fuzzse73/checks.sh`:

- **ngspice,** from a netlist typed from the redraws. Small sounds are within 0.1 dB from 30 Hz to 8 kHz at seven settings of the knobs. Thirteen tones of 10 mV to 1 V, from 110 Hz to 5 kHz: the strongest harmonic within 0.2 %, and the first six within 0.1 dB.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places, but for resistors of 1 GΩ that the solver needs, and the same gain within 0.01 dB.
- **The guitar's jack** with nothing in it gives back what came in, within 0.01 dB from 30 Hz to 12 kHz.
- **Knobs** make no sound by themselves, and don't click when a host moves them in steps of 512 samples.
- **Rates** from 44.1 to 192 kHz: the strongest harmonic is as loud within 0.1 dB.
- **What could throw it off:** noise ten times over full scale with the knobs jumping. Every sample was solved, and it came back to rest.
- **A microvolt** more or less at the input changes a clipped tone by less than 0.01 mV.
- **Tail:** 1 s is reported; it is silent within a quarter of that.

## Recordings

None of an original was found that may be used and says what went in, so nothing here compares ours with a real one: it agrees with the redraws and with ngspice, and no more is claimed. Looked on 1 January 2027, on Wikimedia Commons and by web search.

Nobody has heard ours against a real one or tried it in Logic.
