# Filter-Sy75: how it is made

An effect plug-in based on the Systech Harmonic Energizer, a filter pedal of the 1970s: one peak, with its frequency, its width and its gain on knobs, and an overdrive when the gain is up. How to use it is in the [manual](../plugins/filtersy75/README.md).
Diagram: [filter-sy75-flow.html](filter-sy75-flow.html); select a box for what the original does and what ours does.

The name: Sy for Systech, 75 for the "12/75" on the board of the original that was traced. Nobody is named here as its designer, as the sources name several.

## Sources

| Source | Gives |
|---|---|
| [A tracing](https://schematicsonline.com/wp-content/uploads/2022/11/Systech-Harmonic-Energizer.pdf) of one original, from photographs of it, 2009 | a schematic and the board, "STM # 1300 rev. 2 12/75": every part, the types of the transistors and the chips, the marks on the pots |
| Aion FX's [Parsec](https://aionfx.com/app/files/docs/parsec_documentation.pdf), a copy's document, 2026 | the same circuit drawn again with part numbers, which ours are. The tracing's photographs were gone over again for it, and two faults put right |
| PedalPCB's [Zapper](https://docs.pedalpcb.com/project/Zapper.pdf), another, 2019 | the same circuit, with other chips |
| The chips' [data sheet](https://www.ti.com/lit/gpn/TL022) | how fast they are; little of how far their outputs go |

The maker's own drawing wasn't found, nor volts measured in an original. All three drawings go back to the one tracing, so that they agree is no second witness.

### Where they differ

In ngspice, against the values above:

| Question | Ours | Otherwise |
|---|---|---|
| R6, at BANDWIDTH | 5.1 k, as both copies have it | 51 k on the tracing. BANDWIDTH then goes from about 185 Hz wide to 119, which is next to nothing; with 5.1 k from about 780 to 120. At half the peak is 8 dB higher with 51 k; all the way up, both are the same. Green-brown-red and green-brown-orange are easily taken for each other. Aion FX looked at the photographs again in 2026 and lists the errors it found; this isn't among them |
| C2, into the filter | 10 µF, as on the tracing | 1 µF at Aion FX: 0.2 dB at 30 Hz |
| C9, at the output | 100 nF, as on the tracing, in its schematic and on its board | 1 µF, which Aion FX says the community's schematic listed: nothing to hear |
| R1, at the input | 1 k, as in the tracing's schematic | 10 k on its board: 0.01 dB |
| C1, after it | 2.2 nF, as both copies have it | 2 nF on the tracing: 0.05 dB at 30 Hz |

A builder writes on a forum, read in a search engine's extract only, that 51 k was changed to 5.1 k because the knob then did more and it sounded better. So 5.1 k may be somebody's taste, and not what was in the pedal.

## The circuit

It is solved part by part, all in one piece: [`energizer_circuit.rs`](../crates/synth-dsp/src/fx/energizer_circuit.rs), by [the circuit solver](circuit-solver.md). Its parts are in [one list](../circuits/filtersy75/sound.txt).

1. **A follower,** a 2N5458 with 10 MΩ before it. It doesn't weigh on a guitar's pickup, so no guitar is put before it here, as the fuzzes have.
2. **Three amplifiers in a ring** make the peak: one adds the sound to what comes round, one integrates, and one sets by FREQUENCY how much goes round. BANDWIDTH leads a part of the first one's loss to a capacitor: the less is lost, the narrower and higher the peak.
3. **A fourth amplifier,** up to 51 times by GAIN. It has no diodes. It clips because it runs out of a battery's volts, and that is the overdrive.

Left out: the battery's diode and the transistor after it, which are a steady 7.5 V here, as ngspice has them from 9 V; and the pedal's own bypass, which left the follower in the way. Off is the sound unchanged.

### What the knobs do

FREQUENCY, with BANDWIDTH all the way up and GAIN at 0:

| FREQUENCY | 0 | 25 % | 50 % | 75 % | 100 % |
|---|---|---|---|---|---|
| Peak | 110 Hz | 268 | 458 | 731 | 1145 |
| Against what goes in | +6.1 dB | +1.3 | +0.9 | +0.9 | +1.7 |
| Width, 3 dB down | 57 Hz | 115 | 122 | 123 | 119 |

BANDWIDTH, with FREQUENCY in the middle and GAIN at 0:

| BANDWIDTH | 0 | 25 % | 50 % | 75 % | 95 % | 100 % |
|---|---|---|---|---|---|---|
| Peak against what goes in | −15.4 dB | −12.2 | −9.3 | −5.8 | −1.2 | +0.9 |
| Width | 784 Hz | 544 | 389 | 261 | 156 | 122 |

GAIN adds 10 dB at 25 %, 18 at 50 %, 26 at 75 % and 34 all the way up. The bends of its pot and FREQUENCY's are assumed: 15 % of the ohms at half, as is usual for the A on them.

**BANDWIDTH turned up makes the peak narrower,** which its name doesn't say: that is how the board is wired, and how Aion FX has it.

### How much isn't known

| Instead of ours | What changes, in ngspice |
|---|---|
| The chips stop 0.7 or 2 V from the ends of their supply, not 1 | the clipping begins at 3.8 or 2.2 V, not 3.5 |
| A supply of 9 or 6.1 V, not 7.5 | 4.4 or 2.6 V |
| Chips twice as fast | 0.5 dB less at the highest peak, 2 dB more at 10 kHz |
| Chips that amplify 1,000 times and not 10,000, the least that their sheet promises | 0.6 dB less at the peak |
| A weak or a strong 2N5458 | nothing to hear |

The 1 V is an estimate: the data sheet tells it only for 30 V, and its schematic has one transistor and a current source, or one stage's end, between the output and each end of the supply.

A page quotes one of the makers as saying that it has "around 55 dB" of gain. The circuit has 36.6 at most.

## What is heard of it

- **Without GAIN it turns down.** The peak is at best a little louder than what goes in, and the rest is far below. GAIN lifts both by up to 34 dB.
- **The overdrive is the fourth amplifier's.** With FREQUENCY above about a tenth of its travel the three of the filter are clean up to 1 V at the jack: their third harmonic stays 57 dB under the note and more.
- **Below that, the filter clips too, in loud sounds.** Little goes round there, so the integrator IC2B has to swing further, and it runs out of supply. With FREQUENCY at 0, BANDWIDTH all the way up and GAIN at 0, a 110 Hz tone comes out with a third harmonic 82 dB under it at 0.3 V, 44 at 0.5 V and 28 at 1 V. At 1 V it is 36 dB under with FREQUENCY at 5 %, and 50 at 8 %.
- **It clips evenly,** so odd harmonics come: at the peak with GAIN all the way up, 0.3 V gives a third harmonic 10 dB under the note and a fifth 15 under. Even ones are 70 dB under and lower.
- **The clipped sound isn't filtered.** The peak decides which notes clip, and their harmonics all come out.
- **All knobs up, it is loud:** a tone of 0.03 at the peak gains 36 dB, and one at full scale comes out with peaks 11.7 dB over full scale.

## Decisions

| Question | Choice | Why |
|---|---|---|
| VOLUME | added, an audio pot after the circuit | with GAIN up the pedal is up to 34 dB louder than without. Aion FX's copy has one for that too |
| Loudness | the circuit's, with VOLUME all the way up | GAIN sets it. Where the knobs start, a guitar comes out 3 dB softer than it went in |
| How fine are the steps? | 4 a sample at 44.1 and 48 kHz, 2 at 88.2 and 96, 1 above | [the table below](#cost-and-folding) |
| Mono or stereo? | two circuits with the same knobs | a wide sound stays wide |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions) |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

### Cost and folding

Share of one core of an M5 Pro, the mean of two seconds in stereo, each block the fastest of five:

| | 48 kHz | 96 kHz | 192 kHz |
|---|---|---|---|
| A guitar | 2.9 % | 2.9 | 5.6 |
| A guitar, FREQUENCY turning | 3.2 | 3.8 | 6.9 |
| White noise at full scale | 5.2 | 7.2 | 14.2 |

Folding is the loudest tone that isn't in the sound, against the tone itself, at 48 kHz. All knobs are up, and the tone is at full scale:

| Steps a sample | 442 Hz | 1.1 kHz | 1.5 kHz | 2 kHz | Cost, a guitar |
|---|---|---|---|---|---|
| 2 | −97 dB | −52 | −52 | −55 | not measured |
| **4** | **−97** | **−57** | **−63** | **−69** | **2.9 %** |
| 8 | −97 | −81 | −86 | −88 | 5.8 |

At a tenth of full scale 4 steps give −82 dB at 1.1 kHz, which is the worst, and a guitar's peaks up there are softer than that. So 8 steps weren't worth twice the cost.

## What was checked

By the tests in `crates/synth-dsp/src/fx/energizer_tests.rs`, `scripts/energizer_circuit.py` and the checks in `plugins/filtersy75/checks.sh`:

- **ngspice,** from a netlist typed from the drawings. Small sounds are within 0.1 dB from 30 Hz to 10 kHz at seven settings. Fourteen tones of 3 mV to 1 V, from 110 Hz to 5 kHz: the strongest harmonic within 0.9 %, and the first six within 0.2 % of the strongest. What is left is that the solver's chips amplify a steady sound without end, and ngspice's 10,000 times.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places, but for how each makes a chip, and the same gain within 0.01 dB.
- **Sides:** a tone at one side leaves the other silent, 173 dB below. `a_sound_at_one_side_stays_there` in `crates/synth-dsp/src/fx/tests.rs` asks that of every effect.
- **Knobs** make no sound by themselves, and don't click when a host moves them in steps of 512 samples.
- **Rates** from 44.1 to 192 kHz: a tone is as loud. It runs at 8 to 384 kHz.
- **What could throw it off:** noise ten times over full scale with the knobs jumping. Every sample was solved, and it came back to rest.
- **A microvolt** more or less at the input isn't heard.
- **Tail:** 3 s is reported. What is left then is below −160 dB, also after ten times full scale.

## Recordings

None of an original was found that has its dry sound too, so nothing here compares ours with a real one. Looked on 2 January 2027, by web search.

Nobody has heard ours or tried it in Logic.
