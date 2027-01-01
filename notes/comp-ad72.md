# Comp-Ad72: how it is made

A compressor, a peak limiter and an expander or gate in one, based on Audio & Design's F760X "Compex". All three set one field-effect transistor (FET), which turns the sound down. How to use it is in the [manual](../plugins/compad72/README.md).
The name: Ad for Audio & Design, 72 for the year in which the expander joined the compressor and limiter and the model became F760X, [by Sound on Sound's history](https://www.soundonsound.com/reviews/adr-compex-f760x-rs). The circuit and the panel are those of the revised model of 1974, the first to be called Compex.
Diagram: [comp-ad72-flow.html](comp-ad72-flow.html); select a box for what the original does and what ours does.

**Why this one:** Ray White names "the Audio Design F760 Compressor/Expander/Limiter" among the Radiophonic Workshop's new effects in [his chapter on 1980 to 1983](https://whitefiles.org/rws/r05.htm). No source says on which recordings it was used.

## Sources

| Source | Gives |
|---|---|
| Audio & Design, [drawings of the F760X](http://www.brianroth.com/library/audio+design/compex-schematics.pdf), ADR-760-GR-010, 25 November 1974: "the drawing" | boards A, B and C and the wiring: every resistor, capacitor and transistor type |
| Audio & Design, [brochure](http://www.brianroth.com/library/audio+design/f760x-brochure.pdf) | the panel, what the knobs' positions are called, the meter's scale |
| Studio Sound, October 1977, page 35 | the maker's figures |
| Hugh Robjohns, [ADR Compex F760X RS](https://www.soundonsound.com/reviews/adr-compex-f760x-rs), Sound on Sound, February 2014 | the history, and how the reissue behaves |
| ngspice, with [`compex_circuit.py`](../scripts/compex_circuit.py): the drawing typed a second time, on its own | what the whole circuit does: all comparisons below |

We found no recording of a real one beside its dry sound that we may use. So ours agrees with the drawing, and nothing here says how near a real unit is.

## The circuit

| Part | The drawing | Ours |
|---|---|---|
| Gain cell, board B | 47 kΩ, then a 2N3820 from the sound to ground. A little of the sound goes to its gate, which cancels most of the distortion | the same parts, solved at every step |
| Amplifier, board B | three transistors under feedback, 59 times | its curve |
| OUTPUT and line amplifier, board B | four transistors, 600 Ω | its curve, between two bass cut-offs at 2 Hz |
| Compressor, board A | a transistor that gives the sound both ways up, an amplifier for each, a clamp, a rectifier, and a capacitor with ATTACK and RELEASE | curves, the clamp's two capacitors by hand, the rectifier by its equation (one unknown, about 1.4 rounds), and the last capacitor by a formula |
| Limiter, board B | the same idea with five transistors, and times that are fixed | curves, and its four capacitors by hand |
| Expander, board C | two transistors, two amplifiers, a capacitor that stands on RANGE's volts | curves, and its capacitor by hand |
| Meeting point and inverter, board A | three diodes to one node, then two transistors to the gate | curves |

[The circuit solver](circuit-solver.md) solves what bends and remembers at once. What only bends is solved when the plug-in starts, and played as a curve ([`threefold_curves.rs`](../crates/synth-dsp/src/fx/threefold_curves.rs)). The coupling capacitors, which end the bass below 3 Hz, are left out of the curves.

**The sound runs at twice the host's rate** (below 80 kHz), and so do the compressor and the limiter, because they hear the sound behind the cell. That loop closes one step later, after 10 µs at 48 kHz, and the gate's volts go on by as much as they moved in the last step: otherwise a limiter that acts within 0.1 ms goes 5 dB too far. The plug-in adds no delay.

### What the drawing leaves open

| Question | Ours | Why |
|---|---|---|
| The eleven trimmers | as the maker would set them: least distortion, both halves alike, the limiter at the level that the specification gives | no adjusting procedure was found in readable form |
| The 2N3820's current and shut-off volts, which differ from one to the next | 1.25 mA for a volt squared, 2.02 V | with them the needle moves as printed on the meter, [within 0.055 of its swing](#against-ngspice) |
| How softly it shuts | over 52 mV, as a junction does | the same |
| The 2N3819 followers | 1.5 mA for a volt squared, 2.0 V | the middle of their data sheet. They only follow |
| What full scale in music software is | a peak of 13.8 V, so −18 dB is +4 dBu | the same as in Comp-Te62 |

## Against ngspice

The whole unit as one circuit in ngspice against ours, from socket to socket.

**Levels:** dBm out for a tone of 1 kHz at −28, −24, −20, −12 and −4 dBm, with INPUT and OUTPUT full up and THRESHOLD at 0. Without compression −28 dBm gives 9.1.

| | In ngspice | Ours |
|---|---|---|
| 2:1 | 7.1, 9.0, 10.4, 12.7, 15.0 | 7.1, 9.0, 10.4, 12.7, 14.9 |
| 3:1 | 4.5, 5.3, 6.1, 7.6, 9.4 | 4.5, 5.3, 6.1, 7.5, 9.4 |
| 5:1 | 3.4, 4.0, 4.5, 5.7, 7.4 | 3.5, 4.0, 4.5, 5.7, 7.3 |
| 10:1 | 1.8, 2.0, 2.1, 2.5, 3.2 | 1.8, 2.0, 2.1, 2.5, 3.2 |
| 20:1 | 1.7, 1.8, 1.9, 2.1, 2.6 | 1.7, 1.8, 1.9, 2.1, 2.6 |
| Limiter alone | 9.1, 13.1, 14.0, 14.3, 14.4 | 9.1, 13.1, 14.0, 14.2, 14.4 |

**Expander and gate:** dB that they take at −68, −60, −52, −48, −44 and −36 dBm.

| | In ngspice | Ours |
|---|---|---|
| Expander | 20.4, 19.2, 14.0, 7.0, 0.2, 0 | 20.9, 19.7, 14.4, 7.0, 0, 0 |
| Gate | 19.7, 0, 0, 0, 0, 0 | 20.3, 0, 0, 0, 0, 0 |

**Times,** for a tone of 4 kHz that jumps by 30 dB, by what the cell takes away: milliseconds to 63 % and to 90 % of the way in dB.

| | In ngspice | Ours |
|---|---|---|
| Limiter | 0.16, 0.19 | 0.21, 0.23 |
| ATTACK ·25 | 0.15, 0.96 | 0.17, 0.31 |
| ATTACK 2·5 | 0.55, 5.96 | 0.58, 5.85 |
| ATTACK 25 | 5.6, 12.4 | 5.5, 12.4 |
| Limiter lets go | 27, 53 | 28, 53 |
| RELEASE ·025 | 28, 54 | 27, 51 |
| RELEASE ·2 | 228, 428 | 217, 412 |
| RELEASE AUTO, after 1.5 s of loud sound | 1002, 1980 | 987, 1963 |

With ATTACK at ·25 the last few tenths of a dB creep, so its 90 % falls at another time; at no time in the table is ours more than 0.8 dB from ngspice there.
The figures on the knobs are the capacitor's time by itself. Through the whole circuit ATTACK "2·5 mS" takes 0.55 ms to 63 % and 6 ms to 90 %, and a release of 0.2 s takes 0.23 and 0.43 s.

**Distortion,** second and third harmonic of 1 kHz, in dB below it:

| | In ngspice | Ours |
|---|---|---|
| 2:1, −27 dBm | 68.5, 58.9 | 67.4, 59.1 |
| 2:1, −20 dBm | 60.9, 44.9 | 60.0, 45.1 |
| 5:1, −20 dBm | 59.3, 61.7 | 57.8, 60.8 |
| Limiter, −20 dBm | 54.1, 42.2 | 52.8, 42.1 |
| Limiter, −10 dBm | 50.8, 44.9 | 50.0, 44.6 |

**The meter** stands at 0.316, 0.475, 0.622 and 0.786 of its swing for 4, 8, 12 and 16 dB in ngspice, and within 0.003 of that in ours. The brochure's picture has the marks at 0.262, 0.460, 0.653 and 0.822.

### How gentle it can be

The gentlest setting above 1:1 is 2:1 and the shortest release 0.025 s. So 1.7:1 with an attack of 1 ms and a release of 20 ms is out of its reach. The nearest is 2:1 with RELEASE at ·025: at 8 dB of reduction, ATTACK ·25 takes 4 ms to 63 % and 23 ms to 90 % in ngspice (ours 4 and 28), ATTACK 2·5 7 and 27 ms. Letting go takes about 28 ms to 63 %. A ratio of 1.7:1 appears by itself lower down, because the knee is soft: the slope goes from 1:1 to 2:1 over about 10 dB.

## What it costs

Shares of one core of an M5 Pro, in stereo at 48 kHz:

| | Silence | A chord | White noise above full scale |
|---|---|---|---|
| Compressor | 3.8 % | 5.9 % | 7.8 % |
| and limiter | 4.4 % | 6.1 % | 8.0 % |
| and expander | 5.0 % | 6.9 % | 9.3 % |

When nothing has come in for 30 s it rests and costs nothing. With every circuit solved at each step it took 13 to 45 %. Measured with `what_threefold_costs`.

## Not checked

- Nobody has compared it with a real unit, and nobody has listened to it yet.
- The transformers that could be ordered with it, noise and hum are left out.
- The limiter's pre-emphasis switch came in the 1980s and isn't in the drawing; ours doesn't have it.
