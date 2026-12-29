# Desk-E71: the Synthi 100

For whoever changes Desk-E71, or anything it shares with Grid-E71. How to play it is in [its manual](../plugins/deske71/README.md). [Interactive diagram](deske71-flow.html): each part in Grid-E71 beside the same part here (download it and open it in a browser).
What the original did, from which source, and what is only our choice is in [the findings](findings.md#desk-e71-based-on-the-ems-synthi-100).

Desk-E71 has every module of EMS's specification and all their connections: two matrices of 7,200 printed places, of which 5,488 have something behind them, and a sequencer of 256 events.
It is a synth of its own. Grid-E71's parameters, jacks and sound are unchanged; what both use is in `synth-dsp`.

## Decisions

| Question | Decision | Why, and what it costs |
|---|---|---|
| Can the circuits be copied? | No: the ranges, levels and connections follow EMS's specification and a restored unit's manual; the circuits are those of the nearest EMS module we know | A scan of the schematics exists, behind a check that only a person can pass |
| How do two large matrices fit on a screen? | A page each, with every name readable, and a lens of twice the size | A row is 10 points high at the panel's normal size |
| What does a pin cost? | A pin costs one multiplication, and only modules that lead to an output, the sequencer or a display run | Taking the last pin out of a module resets it |
| What do pins weigh? | White and red carry the volts exactly, green a fifth | The original has one strength. Green is ours; red only marks a pin |
| What does a column do? | It adds up its pins | The specification says the control inputs do. Grid-E71 does the same |
| Outputs | One stereo output for both pan buses | The original has four outputs. The eight channels can still be told apart by panning |
| Left out | The input amplifiers and the rows for external equipment | They need sound from outside. Their numbers stay free on the panel, and new rows go at the end of a board |

## The panel

| Page | Shows |
|---|---|
| CONSOLE | all controls in the original's arrangement, the oscilloscope, the meters, and both matrices small |
| SIGNAL PINS, VOLTAGE PINS | one whole matrix with its names; on the right the search, the pins that are in, and the selected module |
| SEQUENCER | the events of all layers, and the sequencer's controls |

Selecting a module, by its name, in the search or on the console, follows the signal: the module is blue, what reaches it orange, what it reaches green, and both when a loop runs through it. Beside the matrix are
its pins in both directions, which can be clicked to walk along the signal, and its own controls, so a patch can be made without going back to the console.

## Volts

Everything is in the specification's volts: 0.5 V an octave for all oscillators and filters, 0.5 V for twice an envelope's or a slew limiter's time, and 0.5 V for 6 dB of a channel. An oscillator's level at 8 gives ±1 V,
trapezoids and random voltages reach 2.5 V, the joysticks 2 V. Middle C is 0 V, and a new oscillator's dial stands at middle C, so a white pin from a keyboard plays in tune.

## Order and loops

The modules run in one fixed order. What only moves other modules runs once for each sample of the host, the rest twice:

1. Once: keyboards, joysticks, random voltages, sequencer, followers, pitch to voltage, slew limiters, oscillators 10 to 12, envelopes.
2. Twice: oscillators 7 to 9, oscillators 1 to 6, noise, filters, octave bank, ring modulators, envelope signals, reverberation, channels.

A column fed from later in that order gets the volts of the step before, [as in Grid-E71](matrix.md#loops). Measured against the same patch at eight times the rate:

| Filter at | Singing alone | In a loop through a ring modulator |
|---|---|---|
| 300 Hz | 5 cents sharp | 7 cents sharp |
| 1 kHz | 17 | 7 |
| 3 kHz | 44 | 10 |

A row stops at 5 V, a keyboard's pitch and a slew limiter at 15 V, a column at 15 V, and a value that isn't a finite number becomes 0. Nothing sounds until a key, an envelope's button or RUN is touched, or the song starts a sequence that goes by it, and a loaded project or patch waits
for that again.

## Cost

`wires.rs` keeps a short list of pins for each column, and works out backwards from the channels, the sequencer and the displays which modules can be heard. In percent of one core of an M5 Pro at 48 kHz, engine only:

| Pins | Measured | Target |
|---|---|---|
| none | 0.6 | |
| the ten it starts with | 2.1 | 3 |
| one in every column, so that all modules run | 5.5 | 6 |
| every hole | 16 | 15 |

The last is past its target and nobody's patch. Of the patches made for it, Long Playing takes 4.5 with the whole plug-in around it. `cargo test --release -p deske71 cost -- --ignored --nocapture` measures it again.

The open window adds about 15 while the console's meters move, much as Grid-E71's does. Each change of a display draws the whole page, so displays are looked at 25 times a second and no more
(`EVERY` in `crates/synth-panel/src/studio.rs`), and the small matrices are stripes, not 5,488 dots.

## The sequencer

An event has a layer, a start, a stop and two voltages. Layers 1 to 3 have the voltages in 64 steps, layer 4 only a key. `Tape`, in `synth-surface`, holds them for the engine, the panel, the project and patches; in files an event is
`"1 0 5 24 36"`.

- **A step is a semitone** with A, C and E's range dials in the middle, and step 24 is middle C, so what was recorded plays in tune.
- **It records through pins,** as the original did: a voltage and a key have to be pinned to its inputs.
- **The song's clock:** with CLOCK at song, the place in the sequence is worked out from the song's position, so it stays right after a jump or a loop in the host. The length is where layer 4's key resets it through a pin; without
  that pin it is all 8,192 pulses.
- **RECORD doesn't come back with a project** or a patch: loading turns it off (`PRESSED`), so opening one never overwrites its events.

## Files

A patch names its pins, as Grid-E71's do. The two boards share one list, because a name says which board it is on, and a pin between boards is refused. Jacks and parameters are saved by name, so new ones go at the end and old projects stay
valid. A project with 600 pins and all 256 events takes 34 kB.
