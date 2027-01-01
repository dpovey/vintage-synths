# Phase-Eh74: how it is made

An effect plug-in based on the Electro-Harmonix Small Stone: four stages that turn the sound's phase, each round a chip whose gain is a current. How to use it is in the [manual](../plugins/phaseeh74/README.md).
Diagram: [phase-eh74-flow.html](phase-eh74-flow.html); select a box for what the original does and what ours does.

The name: Eh for Electro-Harmonix, 74 for the year that [its maker](https://shop.ehx.com/item/nsmall) and [Wikipedia](https://en.wikipedia.org/wiki/Electro-Harmonix) give. The repairer who traced an early one writes that it was [created in 1974 and released from 1975](https://bernardduur.blogspot.com/2025/01/ehx-small-stone-vintage-versions.html).

## Sources

| Source | Gives |
|---|---|
| R. G. Keen's [drawing of issue J](https://generalguitargadgets.com/wp-content/uploads/ggg_smallstj_sc.pdf), with [its misprints](https://generalguitargadgets.com/wp-content/uploads/smallstj.txt) | every part's value |
| A repairer's [drawings traced from three units](https://bernardduur.blogspot.com/2025/01/ehx-small-stone-vintage-versions.html): one of 1975, and two of issue J, of 1977 and 1979 | the same circuit; what changed from unit to unit |
| Intersil's [data sheet of the CA3094](https://shop.griederbauteile.ch/en/info/c/CA3094AE.pdf), file 598.7 | the chip's 13 transistors, and what it does |

## Which version

Ours is **issue J, as the repairer's drawing dated 1977-05 has it**; the text beside it says 1978. Three drawings show issue J, and the repairer calls it the commonest. Its chips are marked EH1048, and builders replace them with the CA3094.

| | 1975 | Issue J, 1977: ours | Issue J, 1979 |
|---|---|---|---|
| Sweep | two chips, 1 µF | one chip and two transistors, 33 µF | as 1977 |
| Stages, beside each chip | 1.8 k | 1 k | 1 k |
| Feedback | 6.8 nF, 27 k | 3.3 k, 4.7 k, 27 k, 6.8 nF | 2.2 k, 4.7 k, 68 k, 3.3 nF |
| Input amplifier | 1 k and 10 k | 4.7 k and 4.7 k | 5.6 k and 4.7 k |

The one of 1975 is a circuit of its own, drawn by one person. Which one Jean-Michel Jarre played isn't known: "Oxygène", of 1976, was recorded before the earliest issue J that we have a date for.

### Where the sources differ

| Question | The sources | Ours | Why |
|---|---|---|---|
| Six resistors: 47 k or 4.7 k, and so on | Keen's drawing seems to say 47 k; its list of misprints 4.7 k, 3.3 k and 7.5 k | the list | the trace of 1977 agrees with it, that of 1979 but for 2.2 k in place of 3.3 k, and with 47 k the sweep's transistors would get no current |
| The feedback's capacitor | Keen: 0.1 µF. Trace of 1977: 6.8 nF. Trace of 1979: 3.3 nF, on a board that is printed 6.8 nF | 6.8 nF | a trace and the maker's print |
| The chips' inputs | Keen's + and − are the wrong way round, the pin numbers right | the pin numbers | his own note, and only so is a stage stable |
| After the battery | nothing, 470 Ω or 47 Ω | 47 Ω | both traces |
| The chip that sweeps | the drawings put pin 8 on the sensing transistors. A repairer found that a CA3094 doesn't work there, [another](https://falseelectronics.blogspot.com/2019/02/2-70s-electro-harmonic-small-stone.html) that it does | the follower's two collectors joined, as the first says of the EH1048 | with the collectors as in the CA3094 it turns too, 6 % faster and with its lowest current a quarter higher |

## The circuit

[The circuit solver](circuit-solver.md) plays the sound path, [`stone_circuit.rs`](../crates/synth-dsp/src/fx/stone_circuit.rs), at double the host's rate, or at the host's own from 88.2 kHz up.

| Part | Values | Ours |
|---|---|---|
| Input | 100 k, and 270 k to ground, or to the feedback with COLOR on; then 6.8 nF and 470 k | the circuit |
| Amplifier | 2N5088 and 2N5087, twice as loud by 4.7 k and 4.7 k | the circuit, with both transistors |
| Four stages | 27 k in, 27 k back and 1 k to 40 % of the supply at a CA3094; 6.8 nF past it; 10 k at its output. The first has 30 k in | the circuit, with the [chip](#the-chip) |
| Mixer | 30 k from the amplifier, 27 k from the last stage, 0.1 µF and 470 k | the circuit, and 1 M for what follows |
| Feedback | 3.3 k and 4.7 k to ground, 27 k, 6.8 nF | the circuit, loading the last stage with COLOR off too |
| Sweep | a fifth CA3094 with 33 µF; 100 Ω to the other four; two 2N5087s that turn it round | [two turning points and a curve](#the-sweep) |

**Two notches:** a stage passes every pitch as loud as it came, and turns the high ones over. Four in a row turn two pitches by half a turn and by one and a half. Mixed with the sound as it came, those two cancel, the second 5.8 times as high as the first.

| Current for the four chips, in the middle of RATE | COLOR | Notches | Loudest between them |
|---|---|---|---|
| 62 µA, lowest | off | 112 and 655 Hz | +1.1 dB |
| 580 µA, highest | off | 1.04 and 6.0 kHz | +1.2 dB |
| 39.5 µA, lowest | on | 71 and 418 Hz | +6.5 dB |
| 862 µA, highest | on | 1.54 and 8.8 kHz | +6.9 dB, at 324 Hz |

**It is clean.** Each chip sees a thirtieth of the sound, so for most tones at full scale the strongest harmonic, the third, is about 30 dB or more below.

**The sweep comes through a little,** in the pedal as here. A chip that gets less current needs more volts at its input to hold up its follower, so the stages' outputs move by some millivolts: a slow wave, by ngspice of 3 mV at most with COLOR off and 6 mV with it on. Above 100 Hz that leaves 0.03 mV at 0.7 Hz, and 0.4 to 0.7 mV at the fastest sweep. The plug-in's wave is 6.1 mV at most, and above 100 Hz 1.0 mV at the fastest, 60 dB below full scale.

### The chip

`Circuit::ca3094`, in [`transconductance.rs`](../crates/synth-dsp/src/transconductance.rs), knows nothing of this pedal. It is a pair of transistors, two stops, and a follower.

| From the data sheet, typical | Ours |
|---|---|
| 2200 µS at 100 µA into the bias pin, and in proportion | the pair divides 1.14 times that current. The sheet's gain is that much more than a pair with the bias current alone can have |
| 0.2 µA into each input at 100 µA | a gain of 284 |
| pin 6 up to 3 V below the supply with a load of 13 mA | the same, also for the 0.5 mA here, where a real one goes a little further |
| the follower's two transistors amplify 16,000 times together at 3 mA, less below | one transistor with a gain of 4000, for half a milliampere |

A chip such as the CA3080 is the same without the follower; Filter-Ma74 and Desk-E71 have it as `Circuit::pair`.

**Against the sheet's 13 transistors in ngspice,** at four settings: small sounds are within 0.25 dB, and 0.6 in a notch; 16 tones up to 1 V are within 3 %. At 2 V, twice full scale, a tone is up to 18 % off, mostly because the chip is simplified.

### The sweep

The fifth chip fills 33 µF with a steady current, which RATE sets, and empties it with the same. The follower turns the capacitor's volts into the current for the four stages, and the two transistors see that current in its collector. They turn the chip round at a least and at a most: about 62 and 580 µA with COLOR off, 39.5 and 860 with it on.
Between them the current bends as a transistor's does, so the notches spend half of each turn in the lowest third of their way.

[`stone_sweep.rs`](../crates/synth-dsp/src/fx/stone_sweep.rs) has those two currents from ngspice, at the slowest and the fastest RATE, and the curve between as formulas, worked out about 3000 times a second with straight lines between.

- **RATE** goes from 0.132 to 19.0 turns a second with COLOR off, and from 0.090 to 13.3 with it on: the capacitor has further to go. These are the whole pedal's speeds. The sweep by itself is 2.6 % faster, as the sound path's current lowers the supply that both share.
- **The two currents part a little as it gets faster.** With COLOR off the least is 66 µA at the slowest and 57 at the fastest, and the most 575 and 591. Ours go from the one to the other with the square root of the speed, which is within 1 % of ngspice in the middle of RATE.
- **A tick at each turn is left out.** As the two transistors turn over, the real chips' current jumps for less than a microsecond. Below 20 kHz that is 0.3 mV at most.
- **ngspice has to be held to small errors here,** with `reltol` at 1e-6. With its usual settings its own errors turn the two transistors over too early, and the sweep comes out up to 1.8 times too fast.

## Decisions

| Question | Choice | Why |
|---|---|---|
| What RATE shows | turns a second with COLOR off | one knob has one scale; the pedal's own slows down with COLOR too |
| COLOR while it sounds | its contacts take 10 ms to go over | a real switch clicks |
| Chips that differ | left out | nobody has measured a set |
| The hiss | left out | as Phase-Mx74 |
| Mono or stereo? | two circuits, one sweep | a wide sound stays wide |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions) |
| A lamp | ours | the original had none; ours needs to show its state |

## What was checked

By the tests in `crates/synth-dsp/src/fx/stone_tests.rs` and `transconductance.rs`, `scripts/stone_circuit.py` and `plugins/phaseeh74/checks.sh`:

- **The sound path against ngspice,** a simulator that shares no code with ours, from a netlist typed separately, with the same chip: at four settings of current and COLOR and six pitches from 30 Hz to 8 kHz a small sound is as loud within 0.05 dB. In 16 tones of 0.1 to 1 V the tone agrees within 0.1 %, and harmonics louder than -60 dB within 0.1 dB.
- **The sweep against ngspice,** at both ends and the middle of RATE: with the whole pedal on one supply, its speed is within 0.1 % with COLOR off and 1 % with it on. Its current at eight moments of a turn is within 4 %.
- **Folding,** at full scale: what comes back is 90 dB below a tone of 9 kHz, and 130 or more below 1 to 5 kHz, at 48 kHz as at 96.
- **What could throw it off:** noise far over full scale with the knobs jumping. Every sample was solved.
- **Sample rates:** as loud within 0.04 dB at 44.1 to 192 kHz.
- **Loudness** with pink noise: 2.6 dB quieter than what comes in with COLOR off, 1.6 with it on. Owners complain of [that loss](https://bernardduur.blogspot.com/2025/01/ehx-small-stone-vintage-versions.html) in the original, and ours leaves it.
- **Cost,** in percent of one core of an M5 Pro, on a busy Mac. White noise at full scale is over the 10 % that we aim at:

  | Host's rate | A chord | White noise at full scale | Silence, before it rests |
  |---|---|---|---|
  | 48 kHz | 6 to 7 | 13 | 3.5 |
  | 96 kHz | 4 | 14 to 26 | 3.3 |
  | 192 kHz | 7 | 27 to 29 | 6.6 |

- **Rests:** two seconds after the sound ends the sound path is no longer worked out, and only the sweep goes on. When sound returns, the nine capacitors are charged as the circuit rests at the sweep's present current, from a table of 17 currents, and the output goes on from zero. In rests of 2 to 4 s that left at most 0.06 mV above 100 Hz at up to 1 turn a second, and 0.3 mV at 5.
- **Left and right:** with a sound of its own each side plays as it does alone.

**What this doesn't show:** nobody has heard it or tried it in Logic. It isn't compared with a real one: no recording was found that has its dry sound and may be used. EGFxSet's phaser is a Phase 45.
