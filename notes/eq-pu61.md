# Eq-Pu61: how it is made

An effect plug-in based on the Pultec EQP-1A, a studio equalizer with valves: a network of pots, capacitors and coils that only takes away, and an amplifier that gives back what it took. How to use it is in the [manual](../plugins/eqpu61/README.md).
The name: Pu for Pultec, the brand of Pulse Techniques, 61 for the year that [Wikipedia](https://en.wikipedia.org/wiki/Pultec_EQP-1) gives for the EQP-1A, after the EQP-1 of 1956. No drawing we have is dated.
Diagram: [eq-pu61-flow.html](eq-pu61-flow.html); select a box for what the original does and what ours does.

The circuit's parts are in [`circuits/eqpu61`](../circuits/eqpu61/), the sound is [`passive.rs`](../crates/synth-dsp/src/fx/passive.rs) with `passive_network.rs` and `passive_circuit.rs`, and the iron [`iron.rs`](../crates/synth-dsp/src/iron.rs).

## Sources

| Source | What it gives |
|---|---|
| [The maker's manual of the EQP-1A](https://archive.org/details/Pultec_EQP-1A_owners_manual) | printed curves, distortion, the amplifier's drawing E-72,658-2 with its volts at rest; a passive network, but the EQP-1R's |
| [A builder's drawing of the EQP-1A's network, 1997](https://recproaudio.com/diy_pro_audio/pultec_eqp1a.htm) | the values of its coils, capacitors and pots |
| [A paper on the passive half](https://repositori.upf.edu/server/api/core/bitstreams/a5b72470-a1f4-4020-a42e-670709310c85/content) | a second reading of the EQP-1R's drawing |
| [CineMag's sheet of the CM-S217D](https://cinemag.com/output/PDF/pdf/CM-S217D.pdf), a copy of the output transformer | its turns, henries, leakage and one distortion |
| Triad's catalogue TR-62, 1962 | the turns and ohms of the input transformer HS-56 and the one between network and valves, HS-29; one distortion of each |

None of them may go into this repository, so the drawings here are only described.

## The circuit

- **The input transformer** feeds the network, with 620 Ω across it.
- **The treble's boost** is a pot whose wiper has a capacitor and a coil in series, a pair for each of seven steps, down to BANDWIDTH. That pot is in series with the pair, so a wide boost is also a lower one.
- **The treble's cut** is a pot with one of three capacitors to the bass's end of the network.
- **The bass's boost** is a capacitor across its pot, at the foot of the network: it lets less of the low notes go to ground. **The cut** is a capacitor across another pot, in the way of the sound. The two have their corners in different places, which is why both at once don't cancel.
- **The amplifier** has two halves of a 12AX7, then two of a 12AU7, in push-pull. The output transformer's third winding feeds back to the first cathodes.
- **With IN / OUT at OUT** the maker leaves the transformers and the amplifier in the way. Ours sets every boost and cut to 0.

## Where the sources differ, and what decided

| Question | Choice | What decided |
|---|---|---|
| The network's values: the manual's drawing is the EQP-1R's, with fewer frequencies; the 1A's are only on a builder's drawing | the builder's | with them the curves are the maker's printed ones of the 1A, 0.73 dB rms off over 53 points |
| The bass at 20 Hz: on the 20 cps step ours lifts 1.9 dB more than the printed curve, and on the 20 and 30 cps steps it cuts 2 dB more | the values | the other steps fit within 0.8 dB with the same parts, and a change for one step would have no source |
| The treble's cut at 5 kcs: ours cuts 1.2 dB more at 10 kHz and 1.7 more at 20 | the values | the steps of 10 and 20 kcs fit within 0.8 dB |
| The steps of the treble: with the builder's 27 mH and 3.3 nF the 16 kHz step peaks at 16.9 kHz | the values | the parts of that time had such tolerances, and the maker's curves can't be read closer |
| Distortion: 0.15 % at +10 dBm by the maker, without a frequency | taken as an upper limit | ours has 0.006 % at 1 kHz and 0.08 % at 50 Hz |

## Decisions

| Question | Choice | Why |
|---|---|---|
| Where does the colour come from? | the transformers' iron, in the lowest notes, and the valves when they are overdriven | the amplifier by itself is almost clean at line level, in ours and in ngspice |
| How is the iron made? | a row of eight stops, which is Rayleigh's law with its loss, and a ninth power where the iron runs out | it gives odd harmonics that grow with the level at once, as iron does, and remembers where it was |
| Digital full scale? | a sine of +22 dBu | the same as Comp-Te62's, so that +4 dBu is at −18 dB |
| DRIVE? | ±18 dB in front, and as much less behind | the original gets dirty only at levels that a host's track seldom has |
| Do the switches click? | no: capacitors and coils glide to their new size | a step that the host automates would click in the original |
| How fast does it run? | four times 44.1 or 48 kHz, twice a higher rate | the treble's curves reach 20 kHz, and what clips folds back |
| One or two channels? | two units with the same knobs. While both sides are the same, one works for both | half the work for a mono track, to the same bits |
| The line that it plays into? | 600 Ω | the output transformer's rating, and what the maker measured with |
| On the effects board of every synth? | no, a plug-in only | as [Wah-Du82](wah-du82.md#decisions) |

## What the solver learned

Both are in `tangent.rs`, which Organ-H55 and Rotor-Le63 use too:

- **It walks where it can't jump.** Full-scale noise at a low sample rate moved a grid so far in one sample that Newton's method found no answer. That sample is now reached from the last one in 64 pieces. With it no sample is missed at 8, 48 and 384 kHz.
- **The number of valves is known to the compiler,** which takes a third off the time of a search. Organ-H55 takes 8.7 % of a core for what took 10.0. Its 13 digests changed: the largest difference is 1.2e-7 of full scale, 149 dB below it (F-1966).

## Assumed

- **The iron between its published points.** Each transformer has one distortion at one level in print. `scripts/iron_fit.py` fits how soon it runs out to that; the rest of the curve is the usual shape.
- **The henries of HS-56 and HS-29,** 10 and 100: what the catalogue promises at the lowest notes, with room to spare. **The ohms of S-217-D's windings,** 300 and 30.
- **The coil's wire,** 24 Ω at every tap.
- **The 12AU7's halves are 5 % apart,** one up and one down. This alone makes the second harmonic, 0.013 % at +17 dBm.
- **How the pots turn:** the bass's with the usual curve of an audio pot, the treble's evenly. Their kinds are on the builder's drawing, the curve isn't.
- **Full scale,** as above.

## What was checked

By `crates/synth-dsp/src/fx/passive_tests.rs`, `scripts/eq_circuit.py` and the checks in `plugins/eqpu61/checks.sh`:

| What | Result |
|---|---|
| Full boosts and cuts of bass and treble at every step that the maker printed | 0.73 dB rms off at 53 points, 2.1 dB at most. The page was read by eye to about 0.4 dB |
| Treble boost at all seven steps | sharp 17.9 to 18.8 dB, broad 9.6 to 10.6; the maker says 18 |
| Volts at rest | 138.8, 1.31, 1.11, 29.1 and 38.8 V; the drawing has 140, 1.3, 1.1, 31 and 40 |
| Gain at 5 settings of the knobs against ngspice, from a netlist typed apart from our list, without the iron | within 0.05 dB for most, 0.21 at most, beside a sharp peak at 16 kHz |
| Harmonics of 1 kHz against ngspice | level within 0.5 %, second and third within 15 % |
| With its knobs at 0, against 1 kHz | −0.27 dB at 20 Hz, −0.34 at 5 kHz, −0.85 at 10, −1.19 at 15 and −1.41 at 20 kHz. The maker promises +0 and −1 |
| Distortion | 20 Hz: 0.18 % at 0 dBm, 0.96 at +18. 50 Hz: 0.08 % at +10, 0.35 at +21. 1 kHz: 0.006 % at +10, 0.035 at +21 |
| A soft tone at DRIVE −18 and +18 dB | within 0.3 dB as loud |
| Host rates of 8 to 384 kHz | within 0.03 dB of 48 kHz at 50 Hz to 12 kHz, as far as the rate reaches |
| Loud noise with every knob jumping | every sample solved; 100 dB down 0.92 s after it stops. The host is told 1 s |
| Folding: the worst of six tones at full scale, against the tone | at 44.1 kHz 78 dB below it at DRIVE 0, and 23 to 27 dB at +18 |
| Blocks of 1, 7, 33 and 4800 samples; render and bounce in the plug-in with knobs moving | the same bits |
| A knob or a switch that jumps | no click |
| The demos' loudness | −19.5 LUFS for drums and bass and each of their settings, −23.3 and −23.2 for the voice |
| One core of an M5 Pro at 48 kHz, by cycles at 4.5 GHz | in silence 0.1 %, a mono guitar 6.1 %, full-scale noise 16.5 %. Two different sides, by a test in `synth-dsp`, 12.4 % |

**Against recordings:** none. We found no recording of a real one together with the dry sound that went into it under a licence we can use.

## Next

- A dry and a recorded sweep of one real unit at two levels would settle the iron, and a frequency response the coil's wire and the pots.
