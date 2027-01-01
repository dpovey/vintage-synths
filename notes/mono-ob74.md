# Mono-Ob74: how it is made

For whoever changes [Mono-Ob74](../plugins/monoob74/README.md), the synth based on the Oberheim SEM 1A (1974). Its filter plays from its parts; everything else is a formula in the circuit's own volts, held to a simulation of it.
[mono-ob74-flow.html](mono-ob74-flow.html) is the way through the synth: select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| [Oberheim's drawings of the SEM 1A](https://archive.org/details/Oberheim_SEM_1A_Schematics), eight sheets; only the power supply's is dated, November 1975, revised in May 1978 | the values and parts of the supply, two envelopes, LFO, two oscillators, filter and amplifier, and the notes |
| [Photographs of a module's face](https://modularsynthesis.com/oberheim/sem/sem.htm) | where the controls stand, and what is printed on them |
| [The owner's manual](https://archive.org/details/synthmanual-oberheim-sem-owners-manual) | what each control does |
| Data sheets of the CA3080, 2N4302, 1N4148, 741 and 301A | what the drawing leaves to the parts |

The sheets agree with each other: VCO 2 is VCO 1 with other part numbers, and envelope 2 is envelope 1. What they don't settle:

- **SYNC:** the face has the switch between the oscillators. The sheets show each oscillator's sync input and no switch.
- **The knobs' tapers** aren't given, so how the times and the filter's frequency spread over the travel is our choice.
- **RES at 10:** a real knob keeps a few ohms at its end. Ours has 30 Ω, a guess, and it sets how high the peak gets there.
- **FREQUENCY of a VCO** covers five octaves in the owner's manual. The 374 kΩ on the drawing makes it four, and so does ours.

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
| R138, C18 and R148 bring the signal back from the FETs | before A14 and A16 | the same |
| C18, across the low-pass's 100 k | 10 pF | 7.85 pF |

**Why it doesn't sing:** the band-pass comes back only as damping. At RES 10 the knob's way is shut and the rest of the losses stay: a peak with a Q of almost 100 at 105 Hz, about 85 at 440 and 65 at 1050, and less above. No setting makes it oscillate.

**Three numbers are set to ngspice, not read from the drawing.** The op-amp and the CA3080s are late by less than a microsecond, far less than a sample. That takes away some of C18's damping, so ours is 2.15 pF smaller. The followers and the CA3080s' inputs lose a little, which lowers the frequency by 5 %. And a CA3080 lets some of its output back through its own resistance, 15 MΩ at 500 µA by its data sheet.

### FETs, or perfect followers?

Measured in ngspice, with the FETs and with perfect followers in their place. A small sound differs only in frequency, by 5 to 6 %, and by at most 0.5 dB. At 5 V on the peak with RES 10, the second harmonic is about −36 dB with FETs and −65 dB without. **They stay in the circuit:** loud resonance needs them.

**A real FET also lets a little more through for more volts across it. Ours doesn't.** The data sheet gives only the most that can be: 0.025 a volt. What ngspice makes of it, second harmonic of the low-pass:

| Sound | 0, as ours | 0.01 a volt | 0.02 |
|---|---|---|---|
| 5 V, 200 Hz, RES 0 | −62 dB | −66 | −71 |
| 5 V, 1 kHz, RES 8 | −52 | −56 | −60 |
| 10 V, 1 kHz, RES 10 | −35 | −36 | −36 |

So a real module may have a second harmonic 4 to 9 dB fainter than ours at ordinary settings.

### Beside the formula filters

Octa-Ob80 and Twin-Y77 have formulas for a filter of this kind. Both set to the same frequency and the same peak for a small sound, fed a saw whose ninth harmonic lies on the peak:

| RES, oscillators | Octa-Ob80's formula: each harmonic, on average | the one on the peak | Twin-Y77's: on average | the one on the peak |
|---|---|---|---|---|
| 0, one | 0.1 dB | +0.1 dB | 0.1 dB | +0.1 dB |
| 8, one | 0.3 | +0.4 | 0.3 | +0.6 |
| 8, three | 0.7 | +0.8 | 1.0 | +1.4 |
| 9.5, one | 0.3 | +1.1 | 0.4 | +1.5 |
| 9.5, three | 0.9 | +2.2 | 1.2 | +4.2 |
| 10, one | 0.3 | +4.6 | 0.4 | +12.6 |
| 10, three | 3.3 | +6.0 | 3.6 | +19.2 |

A plus is how much louder the formula is. **With one oscillator and RES up to 8 the difference is 0.6 dB at most,** too little to expect anyone to hear it; nobody has listened. Above that the circuit holds its peak down harder than either formula does. Octa-Ob80's has diodes of its own, and stays within 6 dB; Twin-Y77's filter is linear, as its formula means it to be, and doesn't. Octa-Ob80 is another circuit, with a filter chip, so this says nothing about how well it fits its own original.

## The rest

| Stage | Formula | How far it is from ngspice |
|---|---|---|
| Oscillators | the project's wave with exact edges: a saw of ±4.86 V, a pulse of 8.63 V | the saw within 0.2 dB to the 64th harmonic, 0.3 dB for a note at 5 kHz |
| Pitch | exact | the circuit is 1.4, 3.8 and 10.6 cents flat at 265, 1058 and 4939 Hz before its trimmer for high notes; ours is taken as trimmed |
| Pulse width | the comparator's 9.2 µs taken off each pulse | within 0.5 % of a cycle up to 265 Hz, 1 % at 5 kHz, modulated or not |
| Envelopes | a charge towards 14.09 V that turns at 11.05 V; falls with the same capacitor | 1 % |
| Sustain | the knob loaded by 22 k and 7.5 k | 0.03 V |
| LFO | a triangle through tanh, ±4.1 V | rate 3 %; the third, fifth and seventh harmonics within 1 dB |
| Modulation | the knobs as loaded dividers | pitch within 3 cents, width within 1 % of a cycle |
| Capacitors before the filter and the amplifier | two high-passes, 4.8 and 10.6 Hz | 0.1 dB at 33 Hz |
| Filter's control | a table, an octave a volt and an end at 20 kHz | 0.02 octaves |
| Amplifier | a transistor and 47 k for the gain, tanh for its input | gain 1 %; the third harmonic is −57.6, −45.6, −37.0 and −32.7 dB at 3, 6, 10 and 13 V |

Why formulas: none of these stages bends the sound in a way that depends on the next one, so solving them would cost time and change nothing that these numbers don't show.

## Decisions

| Question | Choice | Why |
|---|---|---|
| What goes in at EXT 1 and 2? | noise and a sub-octave | the module has jacks there, a plug-in needs a source |
| What is EXT at the modulation switches? | one selector for all three: wheel, velocity, pressure, VCO 2, noise | one more switch instead of three. VCO 2 and noise run at the filter's own rate |
| The knobs' tapers | attack and decay by the cube of the travel | the drawing gives only their ends, 3.4 ms to 7.2 s for the attack |
| FREQUENCY of a VCO | semitones, and a FINE knob for what is the top of the same knob on the module | a controller has 128 steps, too coarse for four octaves by ear |
| VCA at ON | waits for the first key | a patch shouldn't start by itself |
| Several voices | four whole modules, on a switch | Oberheim sold the module in instruments of two, four and eight |
| How long the filter rings on after a note | a second behind the shut amplifier, then it is cleared | a note soon after starts over the last one's ring, as on the module; silence costs nothing |
| The panel | the module's arrangement, drawn by us, dark print on ivory, without the maker's name. PLAY, SOURCES and OUTPUT at its sides are ours | whoever knows the module finds its controls |

## What was checked

By `crates/synth-dsp/src/state_filter_tests.rs`, the tests in `plugins/monoob74/src/voice/` and `scripts/sem_circuit.py`, whose netlist was typed from the drawings apart from the Rust code:

- **Small sounds:** the band-pass's peak at 105, 438, 1051, 5213 and 14958 Hz with RES at 0, 5, 8, 9.5 and 10. Heights within 0.1 dB, 0.3 at RES 10. From RES 8 up the frequency is within 0.3 %, 0.7 % at the highest.
- **Loud sounds:** tones of 0.5 to 10 V at eleven settings, low-pass and band-pass: levels within 0.1 dB, 0.2 at RES 10. Second and third harmonics over −60 dB are within 1.7 dB, but for 10 V on the peak with RES 10: there the second is up to 2.3 dB high and one third harmonic 5 dB, −44 for −49.
- **A microvolt** comes through as loud as a volt would. Silence stays within a microvolt.
- **What could throw it off:** noise of 30 V with both knobs jumping a thousand times a second, and the whole synth with every knob jumping. Every sample was solved.
- **Folding:** 10 V at 7 kHz leaves at most −67 dB. In the synth at 48 kHz, a C7: −69 dB for a saw, −72 dB for a pulse, −55 dB for two saws with RES at 10.
- **Cost:** one key takes about 4 % of one core of an M5 Pro at 48 kHz, 5 to 6 % with everything in use and RES at 10, four such keys 22 to 24 %; at rest 0.5 %. The filter alone takes 1.2 to 1.5 % at rest, 2 to 6 % with music and 8 to 10 % with noise of 15 V, more than the mixer can send. Taking the signal back from the FETs, as drawn, makes the filter about a fifth dearer with a saw than taking it after A14 and A16. Measured while other work ran on the Mac.
- **Levels:** the 12 patches play their demo phrases at −18.2 to −17.7 LUFS, with true peaks of at most −1.8 dBTP.

**Not done:** nobody has heard it, neither beside a real one nor by itself. It hasn't been tried in Logic.
