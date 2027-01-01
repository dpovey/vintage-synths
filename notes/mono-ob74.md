# Mono-Ob74: how it is made

For whoever changes [Mono-Ob74](../plugins/monoob74/README.md), the synth based on the Oberheim SEM 1A (1974). Its filter plays from its parts; everything else is a formula in the circuit's own volts, held to a simulation of it.
[mono-ob74-flow.html](mono-ob74-flow.html) is the way through the synth: select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| Oberheim's drawings of the SEM 1A, eight sheets dated November 1975 and revised in May 1978 | every value and every part's type: supply, two envelopes, LFO, two oscillators, filter, amplifier, and the notes |
| Data sheets of the CA3080, 2N4302, 1N4148, 741 and 301A | what the drawing leaves to the parts |

The sheets agree with each other: VCO 2 is VCO 1 with other part numbers, and envelope 2 is envelope 1. Two things aren't on them, and both are our choice: the tapers of the knobs, and where the controls stand on the original's face.

**There is hardly any recording of an original,** and none of single sounds that we found. So Mono-Ob74 claims to agree with the drawing and with ngspice, and nothing about a real one.

## The filter

[`state_filter.rs`](../crates/synth-dsp/src/state_filter.rs), solved part by part by [the circuit solver](circuit-solver.md) at double the host's rate.

| Part | On the drawing | Ours |
|---|---|---|
| A12, a 301A, sums the input, the low-pass and the damping | 220 k for each input, 100 k back | the circuit; the chip as gain with an end at 13.5 V |
| A13 and A15, CA3080s, each charge a capacitor | 300 pF, 2 % | a pair of transistors, and 302 pF: 2 pF for what hangs on it |
| Q39 and Q40, FETs, follow the capacitors | 2N4302 with 15 k to −15 V | the FET, 2 mA and −2 V |
| A14 and A16, 741s, follow the FETs | | perfect |
| RES | 50 k from the band-pass, 33 k and 0.33 µF back to A12 | the circuit |
| D11 and D12 hold loud resonance back | 1N4148s behind 47 k and 10 k | the circuit |
| C18, across the low-pass's 100 k | 10 pF | 6.6 pF |

**Why it doesn't sing:** the band-pass comes back only as damping. At RES 10 the knob's way is shut and the rest of the losses stay: a peak with a Q of about 76 at 1 kHz, more below and less above. No setting makes it oscillate.

**Three numbers are set to ngspice, not read from the drawing.** The op-amp and the CA3080s are late by less than a microsecond, far less than a sample. That takes away some of C18's damping, so ours is 3.4 pF smaller. The followers and the CA3080s' inputs lose a little, which lowers the frequency by 4.5 %. And a CA3080 lets some of its output back through its own resistance, 15 MΩ at 500 µA by its data sheet.

### FETs, or perfect followers?

Measured in ngspice, with the FETs and with perfect followers in their place:

| Sound | Second harmonic with FETs | Without |
|---|---|---|
| ordinary, no resonance | −60 to −75 dB | the same, within the scatter |
| 5 V at the resonance's own frequency, RES 10 | about −36 dB | about −65 dB |

A small sound differs only in frequency, 6 %, and by at most 0.5 dB. **They stay in the circuit:** nothing at ordinary settings needs them, but loud resonance does.

### Beside the formula filters

Octa-Ob80 and Twin-Y77 have formulas for a filter of this kind. Both set to the same frequency and the same peak for a small sound, fed a saw whose ninth harmonic lies on the peak:

| RES, oscillators | Octa-Ob80's formula: each harmonic, on average | the one on the peak | Twin-Y77's: on average | the one on the peak |
|---|---|---|---|---|
| 0, one | 0.1 dB | +0.1 dB | 0.1 dB | +0.1 dB |
| 8, one | 0.3 | +0.4 | 0.3 | +0.5 |
| 8, three | 0.7 | +0.8 | 1.0 | +1.5 |
| 9.5, one | 0.3 | +1.1 | 0.4 | +1.5 |
| 9.5, three | 0.8 | +2.2 | 1.1 | +4.1 |
| 10, one | 0.3 | +4.8 | 0.4 | +13.8 |
| 10, three | 3.2 | +6.1 | 3.5 | +20.4 |

A plus is how much louder the formula is. **With one oscillator and RES up to 8 the difference is half a decibel at most,** too little to expect anyone to hear it; nobody has listened. Above that the circuit holds its peak down harder than either formula does. Octa-Ob80's has diodes of its own, and stays within 6 dB; Twin-Y77's filter is linear, as its formula means it to be, and doesn't. Octa-Ob80 is another circuit, with a filter chip, so this says nothing about how well it fits its own original.

## The rest

| Stage | Formula | How far it is from ngspice |
|---|---|---|
| Oscillators | the project's wave with exact edges: a saw of ±4.86 V, a pulse of 8.63 V | the saw within 0.2 dB to the 64th harmonic, 0.3 dB for a note at 5 kHz |
| Pitch | exact | the circuit is 1.4, 3.8 and 10.6 cents flat at 265, 1058 and 4939 Hz before its trimmer for high notes; ours is taken as trimmed |
| Pulse width | the comparator's 9.2 µs taken off each pulse | what remains is under 0.5 % of a cycle |
| Envelopes | a charge towards 14.09 V that turns at 11.05 V; falls with the same capacitor | 1 % |
| Sustain | the knob loaded by 22 k and 7.5 k | 0.03 V |
| LFO | a triangle through tanh, ±4.1 V | rate 3 %, harmonics as fitted |
| Filter's control | a table, an octave a volt and an end at 20 kHz | 0.02 octaves |
| Amplifier | a transistor and 47 k for the gain, tanh for its input | gain 1 %; the third harmonic is −57.6, −45.6, −37.0 and −32.7 dB at 3, 6, 10 and 13 V |

Why formulas: none of these stages bends the sound in a way that depends on the next one, so solving them would cost time and change nothing that these numbers don't show.

## Decisions

| Question | Choice | Why |
|---|---|---|
| What goes in at EXT 1 and 2? | noise and a sub-octave | the module has jacks there, a plug-in needs a source |
| What is EXT at the modulation switches? | one selector for all three: wheel, velocity, pressure, VCO 2, noise | one more switch instead of three. VCO 2 and noise run at the filter's own rate |
| The knobs' tapers | attack and decay by the cube of the travel | the drawing gives only their ends, 3.4 ms to 7.2 s for the attack |
| FREQUENCY of a VCO | semitones, and FINE for VCO 2 | a controller has 128 steps, too coarse for four octaves by ear |
| VCA at ON | waits for the first key | a patch shouldn't start by itself |
| Several voices | four whole modules, on a switch | Oberheim sold the module in instruments of two, four and eight |
| The panel | the drawing's sections from left to right, dark print on ivory | no photograph good enough to copy the arrangement |

## What was checked

By `crates/synth-dsp/src/state_filter_tests.rs`, the tests in `plugins/monoob74/src/voice/` and `scripts/sem_circuit.py`, whose netlist was typed from the drawings apart from the Rust code:

- **Small sounds:** the band-pass's peak at 105, 1048, 5203 and 14929 Hz with RES at 0, 5, 8, 9.5 and 10. From RES 8 up its frequency is within 0.8 % and its height within 0.4 dB; at RES 10 within 0.03 % at the lower three, and 0.7 to 1.9 dB, more as the peak gets narrower.
- **Loud sounds:** tones of 0.5 to 10 V at nine settings, low-pass and band-pass: levels within 0.2 dB, second and third harmonics within 3 dB where they are over −60 dB, but for one third harmonic at −49 that is 5.4 dB high. At 5 V on the peak with RES 10, the second to fifth are −35, −42, −45 and −48 dB, as in ngspice within 1 dB.
- **A microvolt** comes through as loud as a volt would. Silence stays within a microvolt.
- **What could throw it off:** noise of 30 V with both knobs jumping a thousand times a second, and the whole synth with every knob jumping. Every sample was solved.
- **Folding:** 10 V at 7 kHz leaves at most −67 dB. In the synth at 48 kHz, a C7: −69 dB for a saw, −72 dB for a pulse, −55 dB for two saws with RES at 10.
- **Cost:** one key takes 6 % of one core of an M5 Pro at 48 kHz, 9 % with everything in use and RES at 10, four keys 33 %; at rest 0.5 %. The filter is most of it: alone 1.8 % at rest, 6 to 7 % with music and 14 % with noise of 15 V, more than the mixer can send. Measured on a busy Mac, so these are upper figures.
- **Levels:** the 12 patches play their demo phrases at −18.2 to −17.7 LUFS, with true peaks of at most −1.8 dBTP.

**Not done:** nobody has heard it, neither beside a real one nor by itself. It hasn't been tried in Logic.
