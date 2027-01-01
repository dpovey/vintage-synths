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
| Compressor, board A | a transistor that gives the sound both ways up, an amplifier for each, a clamp, a rectifier, and a capacitor with ATTACK and RELEASE | curves, the clamp's two capacitors by hand, the rectifier solved, and the last capacitor by a formula |
| Limiter, board B | the same idea with five transistors, and times that are fixed | curves, and its four capacitors by hand |
| Expander, board C | two transistors, two amplifiers, a capacitor that stands on RANGE's volts | solved, at the host's rate |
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

| | In ngspice | Ours |
|---|---|---|
@@STATIC@@

**Times,** for a tone of 4 kHz that jumps by 30 dB, by what the cell takes away: milliseconds to 63 % and to 90 % of the way in dB.

| | In ngspice | Ours |
|---|---|---|
@@TIMES@@

The figures on the knobs are the capacitor's time by itself. Through the whole circuit ATTACK "2·5 mS" takes 0.55 ms to 63 % and 6 ms to 90 %, and a release of 0.2 s takes 0.23 and 0.43 s.

**Distortion,** second and third harmonic of 1 kHz, in dB below it:

| | In ngspice | Ours |
|---|---|---|
@@DIRT@@

**The meter** stands at 0.316, 0.475, 0.622 and 0.786 of its swing for 4, 8, 12 and 16 dB in ngspice, and within 0.003 of that in ours. The brochure's picture has the marks at 0.262, 0.460, 0.653 and 0.822.

### How gentle it can be

The gentlest setting above 1:1 is 2:1, the shortest release 0.025 s. At 8 dB of reduction that lets go in @@GENTLE@@ A ratio of 1.7:1 appears by itself lower down, because the knee is soft: the slope goes from 1:1 to 2:1 over about 10 dB.

## What it costs

@@COST@@

## Not checked

- Nobody has compared it with a real unit, and nobody has listened to it yet.
- The transformers that could be ordered with it, noise and hum are left out.
- The limiter's pre-emphasis switch came in the 1980s and isn't in the drawing; ours doesn't have it.
