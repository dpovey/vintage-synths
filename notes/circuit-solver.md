# Circuits from their parts, in linked modules

For whoever gives a synth's circuit its parts back, so that one can be changed. The first is Bass-R81's filter: its circuit matches a transistor-by-transistor
simulation 5 to 37 dB more closely than the formula that the plug-in plays (F-573). It is off unless `Voice::with_parts` turns it on.
[Interactive diagram](circuit-solver-flow.html): each module today and as a circuit (download it and open it in a browser).

| Piece | Where | Does |
|---|---|---|
| `Circuit` | `crates/synth-dsp/src/circuit.rs` | the parts list: resistors, capacitors, op-amps, transistors at a fixed current |
| `Circuit::pair`, `diode`, `swept` | `crates/synth-dsp/src/solver.rs` | parts that bend: two transistors that share a current, a diode, a resistor that moves |
| `Module` | the same | one circuit, solved at each sample |
| `Links` | the same | joins modules, with the same answer as one circuit |
| `Linked`, `Whole` | `crates/synth-dsp/src/bass_filter.rs` | the example: three modules, and the same in one piece to test them against |

## Give a circuit its parts

1. **Get the drawing**, with values. Note where each is from, as in [schematics](schematics.md).
2. **Cut it into modules** where few wires cross. After an op-amp's output, or a follower's that is hardly loaded, one link goes on. Where the next module loads this one, a second link
   takes the current back. A circuit that is the same on two sides needs only the difference: see the top of `bass_filter.rs`.
3. **Make a knob's part move, not the circuit.** A current is the `size` of a pair, a resistance is `swept`. Building a `Module` allocates, so never while it plays.
4. **Keep transistors as transistors inside a feedback loop.** Followers taken as perfect lose 1 to 2 % too little. Near ringing, that alone put the
   filter 3.5 dB off.
5. **Test it** against the circuit in one piece, against the formula, and against a simulation that shares no code with it, as
   [`bass_filter_circuit.py`](../scripts/bass_filter_circuit.py) is.
6. **Leave the formula as it is.** It plays while the parts are stock. Changing over what people hear is a separate decision, by ear.

## What it costs

One voice at 48 kHz, oversampled twice, in percent of one core of an M5 Pro. The lower figures are from a quiet Mac, the others from a busy one:

| | Formula | Circuit |
|---|---|---|
| Bass-R81, whole plug-in voice, four patterns | 1.1 to 1.4 | 2.9 to 3.8 |
| The filter alone, 500 Hz | 0.4 to 0.8 | 1.5 to 3.2 |
| The filter alone, 2.5 to 8 kHz with full resonance | 0.4 to 0.8 | 2.8 to 7.3 |

So one voice is affordable. Eight voices of such a filter would take 12 to 58 % with this general code, which is why polyphonic synths need the next step.

## Faster, while it runs

The general code multiplies whole matrices, though most of a circuit's parts don't touch each other. When a part or a wire changes, the plug-in could work out the few steps that
the new circuit needs, as a list, and walk that list for eight voices at a time. No machine code is made, so it works in any host and in a browser. Not built. A trial on a ladder with its feedback,
without the amplifier and the knob, two rounds a sample, eight voices (F-578):

| | CPU, general code = 1 | Differs from the general code by | Can change while the plug-in runs |
|---|---|---|---|
| General, as built | 1 | | yes |
| A list of steps, eight voices at once | 0.4 | -128 dB | yes: made in under 0.1 ms on a quiet core |
| Compiled into the plug-in, eight voices at once | 0.1 | -140 dB | values, not wiring |

So a stock circuit would play from compiled code or its formula, and a rewired one from the list. The new one is made off the audio thread, takes over the capacitors' charge (`Filter::take_over` does that for
linear circuits), and fades in. Voices that are solved together go as many rounds as the slowest needs, which the trial leaves out.

## Which synths can have it

Sizes compare the rows with each other.

| Step | Synths | What changes | Size | Risk |
|---|---|---|---|---|
| 1 | Bass-R81 | the filter's parts on a [schematic page](schematics.md); the amplifier and accent as modules | S | the sound changes slightly, so by ear |
| 2 | Drum-R80, Drum-K79, String-A74 | their parts already sound through `Circuit`; diodes and choppers, joined by hand today, become modules | M | must stay the same to the ear; a drum's stroke is a sudden step, the hardest case |
| 3 | Desk-E71, Grid-E71 | the ladder and the filters, whose values are in `circuits.rs` and `notes/deske71.md` | M | Desk-E71 has many modules, so cost; Grid-E71 must keep its sound |
| 4 | Mono-K78, Wire-Om75 | the filters of the MS-20's service manual; the timbre boards | M | the MS-20's early filter is on Korg's own chip, whose inside isn't drawn |
| 5 | Duo-A78, Twin-Y77 | filters from their service manuals | L | potted or custom chips; Twin-Y77 has sixteen filters, so cost |
| 6 | Quad-R78, Octa-Ob80, Poly-R82, Mono-R82, Poly-S78, Table-P82, Mono-M70 | what is around the filter chip; the chip itself stays a formula, or a pair for each stage | L | polyphony, so cost; for four of them no schematic is among our sources yet: Mono-M70, Mono-R82, Poly-R82, Poly-S78 |
| – | Phase-Cm74, Chorus-R82, Ensemble-A74, Talk-E76, Talk-E77 | not looked into yet | ? | |
| no | Digi-Y83, Hybrid-R87, Sample-F83, Drum-L82, Drum-Ob80, Pitch-Ev75, Tape-70 | digital or sampled, or a tape machine: the sound isn't in a circuit of parts | | |

Frankensynth-26 takes its parts from the others, and gets theirs.

## Noise

Every part's own noise is a small random current beside it, so the solver could take it in where it arises and the circuit would colour it. Nothing does yet. Calculated for this
filter, each source is 76 to 90 dB below the saw. That is where the trace now fed to other filters lies (-80 dB, F-554), so it
would start a filter ringing by itself, and hardly be heard otherwise. The hiss that people know from old machines comes from elsewhere: bucket-brigade delays,
amplifiers after the filter, supplies.

## Limits

- A module needs an answer of its own. An amplifier that is fed back exactly once, with its load in another module, has none and can't be cut there.
- A circuit with a memory, such as a flip-flop, has to keep the loop that remembers inside one module. Cut through it, 1 to 2 % of samples didn't settle in a trial.
- `Curve` has a pair and a diode. A transistor driven until it saturates needs its second junction, which isn't there. In this filter that is the
  amplifier Q21 at its loudest.
- A resistor or capacitor that isn't `swept` changes only by building the module again.
- A circuit that doesn't settle within 100 rounds is silent for that sample, and tries less hard after four in a row. In 200,000 samples of noise, 32 times the saw's level, with the knobs jumping, none did.
