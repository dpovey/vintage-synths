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
| Triad's catalogue TR-62, 1962 | the turns and ohms of the input transformer HS-56 and the one between network and valves, HS-29. No distortion and no leakage |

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
| The network's values: the manual's drawing is the EQP-1R's, with fewer frequencies; the 1A's are only on a builder's drawing | the builder's | with them the curves are the maker's printed ones of the 1A, 0.49 dB rms off over 68 readings |
| How many henries HS-29 has; no source says | 400 | the maker's bass curves, [below](#what-the-curves-say-of-hs-29) |
| The maker's own two pages: the specification has +13.5 dB of bass boost, −17.5 of bass cut and −16 of treble cut, the curves beside it about +16.5, −19.7 and −19. Both have 18 dB of treble boost | the curves | the builder's parts give them |
| The treble's cut at 5 kcs: ours cuts 1.2 dB more at 10 kHz and 1.7 more at 20, the furthest from any reading | the values | the steps of 10 and 20 kcs fit within 0.8 dB |
| The steps of the treble: with the builder's 27 mH and 3.3 nF the 16 kHz step peaks at 16.9 kHz | the values | the parts of that time had such tolerances, and the maker's curves can't be read closer |
| Distortion: 0.15 % at +10 dBm by the maker, without a frequency | taken as an upper limit | ours has 0.006 % at 1 kHz and 0.08 % at 50 Hz |

## Decisions

| Question | Choice | Why |
|---|---|---|
| Where does the colour come from? | the transformers' iron, in the lowest notes, and the valves when they are overdriven | the amplifier by itself is almost clean at line level, in ours and in ngspice |
| How is the iron made? | a row of eight stops, which is Rayleigh's law with its loss, and a ninth power where the iron runs out | it gives odd harmonics that grow with the level at once, as iron does, and remembers where it was |
| Digital full scale? | a sine of +22 dBu | the same as Comp-Te62's, so that +4 dBu is at −18 dB |
| DRIVE? | ±18 dB in front, and as much less behind. It glides over about 0.15 s | the original gets dirty only at levels that a host's track seldom has. The circuit holds loud bass for a moment: turned from +18 to −18 dB at once, a quick DRIVE let 30 Hz jump up by 5.9 dB, this one by 0.8 |
| Do the switches click? | no: capacitors and coils glide to their new size | a step that the host automates would click in the original |
| How fast does it run? | four times 44.1 or 48 kHz, twice 88.2 or 96, and at the host's own rate from 150 kHz on | the treble's curves reach 20 kHz, and what clips folds back. A host at 192 kHz is there already, and pays half. So it folds there about as much as at 44.1 and 48 kHz, and 5 to 14 dB more than it would at twice its rate |
| One or two channels? | two units with the same knobs. While both sides are the same, one works for both; once they have differed, again after half a second in which they come out within −126 dBFS of each other before LEVEL | half the work for a mono track. Nobody hears them join |
| The line that it plays into? | 600 Ω | the output transformer's rating, and what the maker measured with |
| On the effects board of every synth? | no, a plug-in only | as [Wah-Du82](wah-du82.md#decisions) |

## What the solver learned

Both are in `tangent.rs`, which Organ-H55 and Rotor-Le63 use too:

- **Where a sample isn't found, it starts again from elsewhere.** Full-scale noise moves a grid so far in one sample that Newton's method, from the last one, goes round in circles. It then starts from up to 50 other places, spread over the voltages that the parts can have. About thirty such samples were looked at: each had one answer, and a fifth to nearly all of the places led to it. Reaching the sample from the last one in small pieces, as the first version did, missed some. In drums and in noise at seven rates, 8 to 384 kHz, it is needed for about 10,800 samples and misses two, in full-scale noise at 192 kHz; those keep the currents of the sample before. With 200 places it missed one, which took 1.9 ms to give up on: longer than a block of 256 samples lasts there. The review found a sample at 176.4 kHz with three answers: there the sound can land on either. What the last round leaves now and then moves the deepest bass by up to −75 dBFS for a tenth of a second, far below what anyone hears there.
- **The number of valves is known to the compiler,** which takes a third off the time of a search. Organ-H55 takes 8.7 % of a core for what took 10.0. Its 13 digests changed: the largest difference is 1.2e-7 of full scale, 149 dB below it (F-1966).

## Assumed

- **When the iron runs out.** Only the output transformer has a distortion in print, one, and that is its modern copy's: 0.1 % at 20 Hz and 0 dBu. For HS-29 we take 1 % at 20 Hz and +22 dBu, for HS-56 2 % at 10 Hz and +20 dBu. A search engine gave these as the limits on Triad's present sheets, which we couldn't open, and nothing says that they held in 1961. `scripts/iron_fit.py` fits each iron to its one figure; the rest of its curve is the usual shape.
- **HS-56's henries,** 10. From 5 to 30 makes no difference to the curves. **The ohms of S-217-D's windings,** 300 and 30.
- **That HS-29 has no leakage.** The catalogue doesn't give it. If it had some, the top would be less soft (`scripts/eq_circuit.py leakage`): at 20 kHz −1.4 dB without, −0.9 with 10 mH, −0.5 with 20 and −0.1 with 30. The maker's "+0, −1 dB" from 20 Hz to 20 kHz would fit 10 to 30 mH. That is a hint and no measurement, so it stays at none.
- **The coil's wire,** 24 Ω at every tap.
- **The 12AU7's halves are 5 % apart,** one up and one down. This alone makes the second harmonic, 0.013 % at +17 dBm and 1 kHz. What it leaves standing in the output transformer's iron changes that by a tenth at most.
- **How the pots turn:** the bass's with the usual curve of an audio pot, the treble's evenly. Their kinds are on the builder's drawing, the curve isn't.
- **Full scale,** as above.

## What the curves say of HS-29

The bass leaves the network through HS-29, so with few henries the boosts and cuts at 20 Hz would be larger than the printed ones. `scripts/eq_circuit.py henries` runs the whole in ngspice with 50 to 3,000 H and compares it with the maker's bass curves, read by eye to about 0.4 dB. Two of the eight curves, BOOST at 20 cps and ATTEN at 30, were held back from the choice:

| HS-29 | The six curves it was chosen by, dB rms | The two held back |
|---|---|---|
| 100 H | 1.49 | 1.61 |
| 300 H | 0.38 | 0.67 |
| **400 H** | 0.32 | 0.62 |
| 600 H and more | 0.31 | 0.56 to 0.59 |

So the curves say only that it is more than about 300 H. 400 is the least that fits as well as any. In the plug-in, by its own test, the two held back are 0.62 dB rms off and 1.3 at most.

An earlier version had 100 H and called it a fault of the printed curves that they differed by 2 dB at 20 Hz. Its test had left out 15 readings of the page, eight at 10 Hz and seven others, which show it. All 68 are in the test now.

## For another unit with transformers

`iron.rs` is the iron by itself. `passive_circuit.rs` has a transformer with its windings in a valve circuit (`windings`, `Amplifier`), `passive_network.rs` two that only hand on.

**What you have to give,** in [`circuits/types.txt`](../circuits/types.txt):

| Value | Where it comes from | If no source has it |
|---|---|---|
| `turns`, `loads`, `third` | the ratio of ohms in a catalogue: turns are its root | nothing can stand in for it |
| `first`, `second`, ohms of the windings | the catalogue, or a meter on a real one | assume, and say so |
| `henries` of the first winding | a sheet, or a curve of the whole unit in the bass, as above | the curves of a unit give a lower limit at best |
| `leakage` | a sheet, or the top of a curve | none, and list it: it changes the top octave |
| `full`, the volt-seconds at which the iron has run out | one distortion at a known level and low frequency: `scripts/iron_fit.py` | assume a distortion, never a `full`, so that a reader can judge it |
| `stands`, what always stands in the iron | the difference of two plates' direct currents, times half the henries | 0; in a push-pull stage it hardly counts |

**How to use it:**

1. Put the winding into the circuit with its `henries`, as an ordinary coil. That is the iron for a soft sound.
2. Add up the coil's volts to its flux, sample by sample, as a plain sum. **Don't let that sum leak.** The iron remembers where it was; if the flux creeps back to 0 and the iron doesn't, a steady voltage comes up by itself in the silence after a low note.
3. Give the flux to `Iron::process`. It gives only the amperes *beyond* the coil's own. Feed them back as a current into the core, in the next sample.

**Where the limits are:**

- The current comes one sample late. That is little at the 176 kHz and more that it runs at here. A host at 8 kHz, for which it runs at 32, has the same curve as one at 48.
- It knows nothing past 1.5 times `full`: it stays there. A unit that drives its iron deep into the end needs a curve of its own.
- One distortion fixes one point. The growth with the level (Rayleigh's law: ten times the flux, ten times the share) and the sharpness of the end are the usual shape, not that transformer's.
- No loss from eddy currents, and no capacitance of the windings. Both belong to the top octaves.
- `Iron` holds state for each channel: `follow` when one channel takes over another's, `clear` at a reset.

## What was checked

By `crates/synth-dsp/src/fx/passive_tests.rs`, `scripts/eq_circuit.py` and the checks in `plugins/eqpu61/checks.sh`:

| What | Result |
|---|---|
| Full boosts and cuts of bass and treble at every step that the maker printed | 0.49 dB rms off at 68 readings, 1.7 dB at most. The page was read by eye to about 0.4 dB |
| Treble boost at all seven steps | sharp 17.9 to 18.8 dB, broad 9.6 to 10.6; the maker says 18 |
| Volts at rest | 138.8, 1.31, 1.11, 29.1 and 38.8 V; the drawing has 140, 1.3, 1.1, 31 and 40 |
| Gain at 5 settings of the knobs against ngspice, from a netlist typed apart from our list, without the iron | within 0.05 dB for most, 0.21 at most, beside a sharp peak at 16 kHz |
| Harmonics of 1 kHz against ngspice | level within 0.5 %, second and third within 15 % |
| With its knobs at 0, against 1 kHz | +0.01 dB at 20 Hz, +0.02 at 50 and 100, −0.33 at 5 kHz, −0.84 at 10, −1.19 at 15 and −1.40 at 20 kHz. The maker promises +0 and −1 |
| Distortion | 20 Hz: 0.19 % at 0 dBm, 1.10 at +18. 50 Hz: 0.08 % at +10, 0.35 at +21. 1 kHz: 0.006 % at +10, 0.035 at +21 |
| Each iron by itself at 20 Hz, third harmonic | input transformer 0.34 % with 17.4 V at the top of the wave going in, HS-29 0.01 %; output transformer with its valves 0.75 % with 1 V from grid to grid |
| DRIVE turned at once from +18 to −18, 12 to 0, 6 to 0 and −18 to +18 dB, at 30, 60 and 100 Hz | at most 0.8 dB louder than the louder of the two settings |
| A soft tone at DRIVE −18 and +18 dB | within 0.3 dB as loud |
| Host rates of 8 to 384 kHz | within 0.03 dB of 48 kHz at 50 Hz to 12 kHz, as far as the rate reaches |
| Noise thirty times full scale with every knob jumping, 52 runs at 8, 48 and 384 kHz | every sample solved, 87 times full scale at most, 100 dB down 1.2 s after it stops |
| After notes of 20 to 40 Hz, cut off at four places of the wave | nothing comes up by itself; 100 dB down after 1.0 s, at rest after 3.0. The host is told 1.5 s |
| Folding: the worst of seven tones of 3 to 19 kHz at full scale, against the tone | at DRIVE 0 78 dB below it at 44.1 kHz, more than 110 at 48 to 192; at DRIVE +18 only 18 to 24 below 20 kHz, at every rate |
| The five faults that the first version's tests let through: no standing flux, either small iron 40 % smaller, BOOST that turns evenly, a tail of 0.05 s | each planted again, and each fails a test now |
| Blocks of 1, 7, 33 and 4800 samples; render and bounce in the plug-in with knobs moving | the same bits. After a pause, blocks that aren't a multiple of 32 samples can differ: that is the shared `Slot`'s way of resting, and is mended on a branch of its own |
| A knob or a switch that jumps | no click |
| The demos' loudness | −19.5 LUFS for drums and bass and each of their settings, −20.3 for the voice, without and with |
| One core of an M5 Pro, the plug-in at 48 kHz, by cycles at 4.5 GHz | in silence 0.1 %, a mono guitar 6.2 %, full-scale noise 17.7 % |

What it costs by a test in `synth-dsp` (`what_it_costs`), in per cent of that core: the middle block of 256 samples, and the slowest of 2 seconds in brackets. Noise at full scale is the worst there is, and no music.

| | 48 kHz, mono | two sides | 192 kHz, mono | two sides |
|---|---|---|---|---|
| a chord | 6 (7) | 11 (13) | 5 (6) | 10 (12) |
| noise | 8 (11) | 17 (21) | 9 (11) | 18 (21) |
| noise, treble BOOST 10 | 17 (23) | 35 (43) | 13 (16) | 26 (32) |
| noise, DRIVE +18 dB | 23 (27) | 45 (53) | 29 (58) | 60 (133) |

In the last corner a block took longer than it lasts, and the sound would break up. That was with up to 200 places for a sample that isn't found. With today's 50 such a sample should take about 0.5 ms, by calculation; the table hasn't been measured again since.

**Against recordings:** none. We found no recording of a real one together with the dry sound that went into it under a licence we can use.

## Next

- A dry and a recorded sweep of one real unit at two levels would settle the iron, and a frequency response the coil's wire and the pots.
