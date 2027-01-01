# Echo-Eh78: how it is made

An effect plug-in based on the Electro-Harmonix Deluxe Memory Man, model EH-7850, of 1978: two delay chips in a row, with a compander round them, feedback, and a slow oscillator that moves their clock. How to use it is in the [manual](../plugins/echoeh78/README.md).
The name: Eh for Electro-Harmonix, 78 for the year of the drawing and of the calibration procedure. Diagram: [echo-eh78-flow.html](echo-eh78-flow.html); select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| a hand drawing of the time, "[Deluxe Memory Man w/Chorus/Vibrato, EH-7850](https://davidmorrin.com/notes/effects/delay/eh-7850/)": "the drawing" | the whole circuit with its values. Its clock amplifier, a CD4049, is marked "omitted after 12/15/78", so it is the circuit up to that day |
| Howard Davis' [calibration](https://davidmorrin.com/notes/effects/delay/eh-7850-calibration/) of 1 August 1978, as edited by the site's owner | what each trimmer is set to, levels and treble at five places, the clock's ends and the oscillator's speeds |
| a [later drawing](https://www.synthxl.com/electro-harmonix-deluxe-memory-man/) | the same circuit, with three other values |
| madbean's [Total Recall](https://madbeanpedals.com/projects/_folders/Delay/pdf/TotalRecall24.pdf), a clone | a tracing of a board, which settles two of the three; the clock that one build measured |
| data sheets of the NE570, the MN3005 and the CD4047 | [the compander](compander.md), [the delay chip](bucket-brigade.md), the clock's gates |

**Where the two drawings differ:**

| Part | The drawing | The later one | Ours |
|---|---|---|---|
| the oscillator's supply resistor | 13 k | 120 k | 13 k, as in the clone |
| one of the two resistors at the diode | 27 k | 2.7 k | 27 k, as in the clone |
| the capacitor into the compressor's amplifier | 5 µF | 4.7 µF | 5 µF; no difference to hear |

We found no recording of one beside its dry sound that we may use.

## The circuit

[`chip_echo.rs`](../crates/synth-dsp/src/chip_echo.rs) has the order of things, [`circuits.rs`](../crates/synth-dsp/src/chip_echo/circuits.rs) the amplifiers and [`clock.rs`](../crates/synth-dsp/src/chip_echo/clock.rs) the clock.

| Part | What it does | Ours |
|---|---|---|
| First amplifier, LEVEL | 0.22 to 10 times, and cuts off what is too loud. This is the dry sound | the circuit, with its ends |
| Second amplifier | adds what FEEDBACK gives to the dry sound, with more treble, twice as loud | the circuit, with its ends |
| Compressor, half an NE570 | into half as many decibels | [the compander block](compander.md) |
| Low-pass | three poles, 2 dB up at 2.5 kHz and then steeply down | the circuit |
| Two MN3005 | 4096 stages each, on one clock. Nothing but a level trimmer is between them | [the chip block](bucket-brigade.md), as one row of 8192 |
| Low-pass | five poles round two amplifiers | the circuit |
| Expander, the other half | stretches the sound again | the compander block |
| FEEDBACK | from the expander back to the second amplifier | the circuit |
| Last amplifier | the echo, without the highest treble | the circuit |
| BLEND | the echo against the dry sound; its 10 kΩ, with 150 Ω and 4.7 nF behind the wiper, take treble from both, most in the middle | one pole that follows the knob |
| Clock, slow oscillator | [below](#the-clock) | a curve, and the triangle step by step |

The chips and what follows run at double the host's rate up to 48 kHz, and at the host's own above 80; all that comes before the chips, where the loud sounds are cut off, at double that again.

**Which way up.** The drawing's first amplifier turns the sound over, and the echo comes back turned over against the dry sound. Ours turns both once more, so the dry sound leaves as it came; the echo is upside down beside it, as in the original.

### The clock

A CD4047 makes the clock, and DELAY is its resistor. CHORUS and VIBRATO add a few picofarads to its capacitor: a diode, whose capacity falls with the volts across it, gets a slow triangle. So the pitch moves by a share of the delay, and much DEPTH also shortens the delay.
In ours DELAY stays the middle of the swing instead. For that our DELAY goes on past the original's 105.6 kΩ when DEPTH is up, as far as about 125 kΩ, where the clock still runs in ngspice. So near the top of DELAY our clock is slower than the original's ever is: with DEPTH all the way up and DELAY at 520 ms its period reaches 136 µs, where the original's longest is 127 µs without DEPTH and 119 µs with it. At that end of the swing the chips lose 0.4 dB more at 2.5 kHz and 0.5 dB more at 3.2 kHz than the original does without DEPTH. With DEPTH at 0 nothing differs.

The clock is far too fast to be solved beside the sound. ngspice played it over the knob's range at several voltages, and ours is a curve through them, within 0.4 %.

**One value is fitted:** the clock's capacitor is 280 pF, where the drawing has 240. The calibration says to change it until the longest period is 120 to 140 µs.

| | asked | 240 pF | 280 pF |
|---|---|---|---|
| Longest period | 120 to 140 µs | 112 | 127.3 |
| Shortest | 8 to 10 µs | 8.7 | 9.8 |

With 280 pF the two chips give 40 to 520 ms. How fast the CD4047's gates are is a typical figure of its data sheet: with gates twice as slow the shortest period is 10.3 µs. How the diode stores charge moves it from 9.8 to 7.8.

## Assumed

- The amplifiers, 4558s, stop a volt from either end of the 15.7 V supply, so at 6.85 V either way.
- The NE570's two halves rest at 9.96 and 7.95 V of the supply, by its data sheet's 1.8 V and 30 kΩ. They stop 1 V from its lower end and 2 V from the upper one: that is assumed.
- The MN3005's numbers are its data sheet's for 15 V.
- The clock's diode is a 1N4001, read with some doubt off the drawing; the clone has one.
- All trimmers stand where the calibration puts them.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Which version | the drawing of 1978, with the CD4049 | the only one with both a full drawing and the maker's procedure for it |
| Full scale | 2 V at the input jack | with LEVEL at 0 dB, a track with its tops at −12 dBFS just lights the overload lamp, which is how the manual tells you to set it |
| Stereo | both sides are added | the original has one input |
| Outputs | MIX on both sides, or the original's two jacks, direct left and mix right | |
| SYNC | as in the other echoes: note lengths, halved or doubled until they fit | the original has none |
| FEEDBACK all the way up | runs away, as in the original, and the host is told that the sound doesn't end | the calibration asks for it |
| Hiss? | none, though the blocks can do it | the effect would never rest |

## What was checked

**Against the calibration.** The trimmers are set as it says, which gives the fifth row, and the clock's capacitor is fitted to it. The rest comes from the drawing alone:

| Where | asked | ours |
|---|---|---|
| 0.5 V at 250 Hz into the compressor gives | 0.95 to 1.4 V | 1.20 |
| at the first chip, 250 Hz, 900 Hz, 2.5 and 3.8 kHz | 1.5, 1.5, 2, 1.5 V, then sharply down | 1.50, 1.61, 1.91, 1.49; at 5 kHz 0.86 |
| behind the chips, longest delay, 2.5 and 3.2 kHz | 0 and −3 dB | −1.0 and −3.9 |
| the same, shortest delay, 2.5 kHz | +3 dB | +3.1 |
| level behind the chips, against the compressor's | the same | 1.00 against 1.01 V |
| 1.0 V there gives, behind the expander | 0.6 to 0.8 V | 0.63 |
| how far the chorus moves the clock's period | about 10 % | 9.7; vibrato 8.2 |
| speed of chorus and vibrato | slightly under 1 Hz, about 4 | 0.73, 4.31 |

**Against ngspice,** where the netlist has the compander's own transistors, and an ideal delay line for the chips ([`chip_echo_circuit.py`](../scripts/chip_echo_circuit.py)):

| | Ours against ngspice |
|---|---|
| Level at seven places, 55 Hz to 2.5 kHz | within 0.7 % |
| at 3.2, 3.8 and 5 kHz | up to 2.1, 4.7 and 11 % quieter |
| Echo and dry sound, 0.01 to 1.5 V at 110 Hz to 1 kHz: level | within 0.1 % |
| their third harmonic at 1.5 V and LEVEL up, cut off hard | within 0.1 dB |
| the echo's second harmonic there, 36 to 44 dB down | within 2.6 dB |
| What BLEND leaves of the dry sound up to 15 kHz, and of the echo up to 3.2 kHz, at five places | within 0.16 dB |
| Eight echoes, 60 ms apart, at four settings of FEEDBACK | within 0.5 dB for the first four, 1.3 dB for the eighth, for echoes above a millivolt |

**How it starts.** In silence it stays silent at any setting: new, after a reset, and after a rest. It starts at rest, with the compressor at the small voltage that the NE570's offset gives it, and a sound starts a runaway. The original starts from its own hiss.

**Runaway.** Each setting was judged from its 50th to its 100th round, as a dying echo can still grow at the tenth. The echo goes on by itself from 91 to 93 % of FEEDBACK's turn. All the way up it settles between −0.5 and +2.4 dBFS rms, with tops of up to +4.1, and DELAY moves that point more than the pitch of the sound does. Below it, the host is told a length of tail; the echoes are 60 dB down after about half to two thirds of it.

**Delay:** noise comes back after 40.5, 100.4, 317.4 and 520.4 ms where 40, 100, 317 and 520 were set; the 0.4 ms are the filters'. With DEPTH at 30, 60, 75 and 100 %, pulses sent at 23 places of the swing come back after 499.5 to 500.1 ms on average for 500, and after 519.5 to 520.1 for 520.

**Folding back:** tones of 3 kHz leave nothing else above 72 dB below them, at up to +20 dB of LEVEL; one of 5 kHz, 65 dB.

Beside that: noise far too loud stays within 9.7 times full scale at 22 to 192 kHz and leaves nothing behind; the usual rates agree within 0.35 dB; a microvolt at the input changes the output by less than one. The foot switch and the OUTPUTS switch bend a steady tone of 110 Hz up to 5.2 times as sharply as it is bent anyway, BLEND 3.6 times, everything else less than twice.

It takes 2.9 to 3.1 % of one core of an M5 Pro for a guitar or a chord, up to 3.6 % with the shortest delay and FEEDBACK all the way up, 5.8 to 6.7 % for loud noise, and 0.2 % at rest, at 48 kHz, as the plug-in. The effect by itself takes 5.6 to 8.1 % at 192 kHz.

## Not done

- Nobody has heard it beside a real one, and it hasn't been tried in Logic.
- The chips' hiss and the clock's leakage are left out.
- FEEDBACK and BLEND are solved without the little that each changes the other's level, and the jacks carry no load.
- The later issues, without the CD4049, are not among its settings.
