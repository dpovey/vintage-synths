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

**The sound runs at twice the host's rate** (below 80 kHz), and so do the compressor and the limiter, because they hear the sound behind the cell. That loop closes one step later, after 10 µs at 48 kHz, and the gate's volts go on by as much as they moved in the last step: otherwise a limiter that acts within 0.1 ms goes 5 dB too far.
**The delay:** going to twice the rate and back takes 4.0 to 4.4 samples at 48 kHz, 0.09 ms, depending on the pitch. The host isn't told, as with our other effects that do the same.

### What the drawing leaves open

| Question | Ours | Why |
|---|---|---|
| The eleven trimmers | as the maker would set them: least distortion, both halves alike, the limiter at the level that the specification gives | no adjusting procedure was found in readable form. [How much hangs on them](#the-trimmers) |
| The 2N3820's current and shut-off volts, which differ from one to the next | 1.25 mA for a volt squared, 2.02 V | with them the needle moves as printed on the meter, [within 0.055 of its swing](#against-ngspice) |
| How softly it shuts | over 52 mV, as a junction does | the same |
| The 2N3819 followers | 1.5 mA for a volt squared, 2.0 V | the middle of their data sheet. They only follow |
| What full scale in music software is | a peak of 13.8 V, so −18 dB is +4 dBu | the same as in Comp-Te62 |

## Against ngspice

The whole unit as one circuit in ngspice against ours, from socket to socket.

**Levels:** dBm out for a tone of 1 kHz at −28, −24, −20, −12 and −4 dBm, with INPUT and OUTPUT full up and THRESHOLD at −10 dB. Without compression −28 dBm gives 9.1.

| | In ngspice | Ours |
|---|---|---|
| 2:1 | 7.1, 9.0, 10.4, 12.7, 15.0 | 7.1, 9.0, 10.4, 12.7, 14.9 |
| 3:1 | 4.5, 5.3, 6.1, 7.6, 9.4 | 4.5, 5.3, 6.1, 7.5, 9.4 |
| 5:1 | 3.4, 4.0, 4.5, 5.7, 7.4 | 3.5, 4.0, 4.5, 5.7, 7.3 |
| 10:1 | 1.8, 2.0, 2.1, 2.5, 3.2 | 1.8, 2.0, 2.1, 2.5, 3.2 |
| 20:1 | 1.7, 1.8, 1.9, 2.1, 2.6 | 1.7, 1.8, 1.9, 2.1, 2.6 |
| Limiter alone | 9.1, 13.1, 14.0, 14.3, 14.4 | 9.1, 13.1, 14.0, 14.2, 14.4 |

**THRESHOLD** counts down from the limiter's level, as the maker says (Studio Sound, 1977: "calibrated at peak limiter threshold and marked 0 –20 dBm"). dBm out at 20:1 for −16 dBm in; the limiter by itself gives 14.2.

| | 0 | −2 | −4 | −6 | −8 | −10 | −12 | −14 | −16 | −18 | −20 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Ohms | 0 | 680 | 1.5 k | 2.2 k | 3.9 k | 5.6 k | 8.2 k | 12 k | 22 k | 39 k | 100 k |
| In ngspice | 13.6 | 10.7 | 8.3 | 6.7 | 3.9 | 2.0 | −0.1 | −2.2 | −5.3 | −7.7 | −10.4 |
| Ours | 13.6 | 10.7 | 8.3 | 6.7 | 3.9 | 2.0 | −0.1 | −2.2 | −5.3 | −7.7 | −10.4 |

So the drawing's resistors make the steps 2.4 dB on average instead of 2.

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
| Expander opens, EXP ATTACK .02 | 0.10, 0.12 | 0.12, 0.15 |
| EXP ATTACK 2 | 0.34, 0.64 | 0.38, 0.67 |
| EXP ATTACK 40 | 4.3, 6.8 | 4.4, 6.8 |
| Expander shuts after −30 dBm | 108, 170 | 106, 167 |

The expander's are for 1 kHz between −65 and −30 dBm, with its RELEASE at 0.35. A loud sound charges its capacitor to 24.0 V and no further, because there the gate of the transistor behind it conducts; ours holds it there. The compressor's capacitor never gets that high.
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

**Clipping,** with everything off and both knobs full up, 1 kHz: dBm out, and the third harmonic in dB below it.

| In | In ngspice | Ours |
|---|---|---|
| −20 dBm | 16.97, 44.9 | 17.01, 45.1 |
| −17 dBm | 19.72, 33.0 | 19.74, 32.3 |
| −14 dBm | 20.71, 16.9 | 20.75, 16.4 |
| −10 dBm | 21.21, 11.9 | 21.21, 11.8 |
| 0 dBm | 21.39, 10.2 | 21.45, 9.7 |

The second harmonic is within 2 dB up to −14 dBm. Above, it is too weak by 9 dB at −10 dBm and 23 at 0: the capacitors of a circuit that clips move and make its two halves uneven, and ours stand still.

**The meter** stands at 0.316, 0.475, 0.622 and 0.786 of its swing for 4, 8, 12 and 16 dB in ngspice, and within 0.003 of that in ours. The brochure's picture has the marks at 0.262, 0.460, 0.653 and 0.822.

### Where the drawing and the maker's figures differ

| | The maker, in Studio Sound | The drawing, in ngspice |
|---|---|---|
| The limiter lets go in | 250 ms | 53 ms to 90 %. The drawing's 4.7 µF and 15 kΩ, both plain to read, make 70 ms; 250 would take about five times either |
| The limiter's distortion at +14 dBm | under 0.3 % | 0.8 % (third harmonic at −20 dBm in) |

Ours follows the drawing in both.

### The trimmers

At 5:1 from −10 dB, a tone at −20 dBm, in ngspice:

| Trimmer | Ours | Moved | What that does |
|---|---|---|---|
| DIST NULL | 0.73 | 0.6 | second harmonic from −59 to −39 dB |
| INV SET | 0.5 | 0.6 | the cell is 30 dB down at rest |
| INV SET | 0.5 | 0.4 | it turns down 5 dB less |
| FET BIAS | 0.75 | 0.5 | 9 dB less sound at rest |

So two real units may differ by far more than ours from ngspice.

### How gentle it can be

The gentlest setting above 1:1 is 2:1 and the shortest release 0.025 s. So 1.7:1 with an attack of 1 ms and a release of 20 ms is out of its reach. The nearest is 2:1 with RELEASE at ·025: at 8 dB of reduction, ATTACK ·25 takes 4 ms to 63 % and 23 ms to 90 % in ngspice (ours 4 and 28), ATTACK 2·5 7 and 27 ms. Letting go takes about 28 ms to 63 %. At 2:1 the knee is soft and goes on past 2: 2 dB more in give 1.6:1 where it turns down by 1 to 2 dB, 2.2:1 at 3 to 4 and 3.5:1 at 9. So 1.7:1, taken from where it begins to the loudest sound, is what it does when it turns that down by about 5 dB.

## What it costs

Shares of one core of an M5 Pro, in stereo, in a release build:

| | Silence | A chord | Drums | White noise above full scale |
|---|---|---|---|---|
| 48 kHz, as it opens (compressor only) | 4.6 % | 7.1 % | 8.6 % | 9.5 % |
| 48 kHz, all three on | 5.8 % | 8.3 % | 9.4 % | 10.1 % |
| 96 kHz, as it opens | 4.7 % | 7.1 % | 8.8 % | 10.4 % |
| 96 kHz, all three on | 6.6 % | 8.7 % | 9.9 % | 11.1 % |
| 192 kHz, as it opens | 9.3 % | 13.6 % | 16.4 % | 19.8 % |
| 192 kHz, all three on | 13.3 % | 16.8 % | 19.2 % | 21.3 % |

A single block of 64 samples with the start of a drum in it takes up to 25 % at 48 kHz, 28 at 96 and 47 at 192.
When nothing has come in for 30 s it rests and costs nothing. With every circuit solved at each step it took 13 to 45 %. Measured with `what_threefold_costs`.

## Not checked

- Nobody has compared it with a real unit, and nobody has listened to it yet.
- The transformers that could be ordered with it, noise and hum are left out.
- The limiter's pre-emphasis switch came in the 1980s and isn't in the drawing; ours doesn't have it.
