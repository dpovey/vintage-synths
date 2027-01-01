# Desk-E71: the Synthi 100

For whoever changes Desk-E71, or anything it shares with Grid-E71. How to play it is in [its manual](../plugins/deske71/README.md). [Interactive diagram](deske71-flow.html): each part in Grid-E71 beside the same part here (download it and open it in a browser).
What the original did, from which source, and what is only our choice is in [the findings](findings.md#desk-e71-based-on-the-ems-synthi-100).

Desk-E71 has every module of EMS's specification and all their connections: two matrices of 7,200 printed places, of which 5,488 have something behind them, and a sequencer of 256 events.
It is a synth of its own. Grid-E71's parameters, jacks and sound are unchanged; what both use is in `synth-dsp`.

## Decisions

| Question | Decision | Why, and what it costs |
|---|---|---|
| Which circuits? | EMS's own drawings for the Synthi 100 wherever they settle one; elsewhere the nearest EMS module we know. [Which is which](#circuits) | The drawings give parts and connections, not a sound. What depends on a trimmer or on one transistor is our choice, and listed |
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

## Circuits

EMS's circuit drawings for the Synthi 100 are [a scan of 63 pages](https://whitefiles.org/rwz/zxe/1977_synthi_100_sch.pdf) from the BBC Radiophonic Workshop's papers. Page 10 has the calibration of serial number 3019; the circuits
themselves are of about 1973, with letters for each issue. They fit the [specification of 1971](https://whitefiles.org/rwz/zxe/1971_synthi_100.pdf) in the modules, their numbers and their ranges. Page numbers below are the scan's.

`circuits.rs` and `synth-dsp`'s `folded.rs` have the parts' values. What changed is measured with the same patch of one module through the build before and the one after, most audible first:

| Module | Drawing (page) | Before, borrowed from | On the Synthi 100 | Measured, before → after |
|---|---|---|---|---|
| Oscillators' sync | 32/06 issue G (18, 19) | our own: a ramp starts the cycle again | a voltage moves the height at which the ramp turns, by 6 to 7 % for a volt, so an oscillator is pulled into step from a few percent away and otherwise runs on | at 1.5 times the other's pitch the square sounded at the other's 262 Hz → its own 392 Hz; close to twice it, 523 Hz in both |
| High-pass filters | 32/01 issue J (13) | our own: 18 dB an octave, singing from the middle of RESPONSE | two integrators, 12 dB an octave, damped by a transistor that RESPONSE shuts, [solved part by part](#the-high-pass-filters-part-by-part); hardly a peak below the middle, then it sings, louder with the knob | three octaves below the corner −48 → −36 dB; at the corner with RESPONSE at 4.5, +19 → −4 dB; singing at 6, +10 dB; at 10, +17 dB |
| Low-pass filters | 33/00 (parts), and the VCS3's filter (connections) | the Synthi A's ladder as others have described it: the ringing grows over the whole lower half of RESPONSE, and it sings from about 5.4 | the same ladder with its own amplifier and response transistor, [solved part by part](#the-low-pass-filters-part-by-part). The lower half of RESPONSE does little, then the pass band sinks and the filter sings from about 5.6, fully by 6.5; the input bends later and unevenly | at the cutoff with RESPONSE at 4.5, +29 → +3 dB; at 6.5 it sings 10 dB louder and an octave or more below the cutoff loses 20 dB |
| Octave filter bank | 32/05 (17) | the Synthi A has none; one resonant pole pair a band | a high-pass and then a low-pass filter for each band, and every other band turned over | an octave from a band's middle −7 → −15 to −17 dB, two octaves −15 → −30 dB; all bands level: 3.2 to 1.6 dB → +1.6 to −2.3 dB |
| Sine and its shape | 32/06 (19) | the Synthi A's: always the full height | diodes round a triangle, [solved part by part](#the-wave-shapers-part-by-part); off centre it becomes arches that get lower, because the shaper runs out | first harmonic with SHAPE at 7.5, −5 dB; at 10, −20 dB |
| Triangle and its shape | 32/06 (18) | always the full height | the ramp folded over, [solved part by part](#the-wave-shapers-part-by-part): the fold moves with SHAPE, and the wave is twice as high at either end | SHAPE at 10: +7 dB |
| Reverberation's level | 31/12, 32/04 (41, 16) | after the springs | ahead of them, so what is in them rings on when it is turned down; a little of the springs stays at MIX 0 | from the drawing |
| Channels' and noises' tone | 32/13, 32/07 (26, 20) | one pole either way | two poles towards the left, one towards the right | far left at 16 kHz −23 → −36 dB (channel), −39 dB (noise); half way left at 4 kHz −5 → −2 dB |
| Ring modulators | 32/00/2 issue C (12) | the Synthi A's, both inputs alike | [solved part by part](#the-ring-modulators-part-by-part): A bends early, B stays clean to about 1 V and comes through itself from about 2 V, and neither passes a steady voltage | two sines of 1.6 V: +1.2 dB; at 0.4 V, A's third harmonic 45 → 30 dB below the sum |
| Pan | 32/14 issue E (27) | equal power | a potentiometer and resistors | middle −3 → −2.5 dB; half way −8 → −6 dB on the far side |
| Envelope followers | 32/10 issue B (23) | the mean, and then its logarithm | the logarithm, and then its mean, through poles at 37 and 33 Hz | 6 dB still count as one step |
| Pitch to voltage | 32/09 issue H (22) | no smoothing | two poles at 40 Hz | its voltage glides for about 10 ms |
| Random voltages | 32/08 (21) | jumps at once | 2.3 ms for a volt | from the drawing |
| Frequency inputs | 32/17 issue F (30), 32/01 | let everything through | 3.3 kHz for oscillators and low-pass filters, 0.8 kHz for high-pass filters | one oscillator bends another's pitch less at high notes |

The drawings confirm what was there for the slew limiters (32/12), the envelopes' four stages and shaper (32/02, 32/03) and the matrices.

**The low-pass filters' own sheet, 32/00 sheet 1, isn't in the scan.** Their circuit is put together from two of EMS's drawings: the layout of the filter board, 33/00, which gives the Synthi 100's parts and is [shown in a film](https://www.youtube.com/watch?v=sIZ5wX58E2M) at 9:28 to 9:35, and the
sheet of the VCS3's filter, page 6 of [YuSynth's scan](http://yusynth.net/VCS3/EMS-VCS3-schema.pdf), which gives the connections and has the same part numbers. Solved with the VCS3's values, it comes within 0.6 V of every voltage printed on that sheet.

### The low-pass filters, part by part

Filters 1 to 4 play from their parts, solved together for every sample by [`Steps`](circuit-solver.md): the ladder, its input pair, the amplifier's five transistors, and the response transistor with both diodes of its gate. An independent simulation in ngspice
(`scripts/synthi_lowpass_circuit.py`) gives the same volts to 1 % of the peak, and singing at 1 kHz the same pitch to 0.2 % ([F-701](findings.md#desk-e71-based-on-the-ems-synthi-100)). From that simulation, with the cutoff at 1 kHz:

| RESPONSE | 0 | 1 | 2 | 3 | 4 | 4.5 | 5 | 5.25 | 5.5 | 5.75 |
|---|---|---|---|---|---|---|---|---|---|---|
| Gain at 50 Hz, dB | 9.3 | 8.7 | 8.1 | 7.4 | 6.5 | 5.9 | 4.3 | 2.9 | 1.1 | sings |
| Gain at the cutoff, dB | 3.8 | 4.1 | 4.5 | 5.1 | 5.9 | 6.5 | 8.2 | 11 | 18 | sings |

- **The lower half of the knob does a little after all.** The transistor's gate is a diode too, and conducts there, which opens the transistor further, and that takes a little more of the feedback away. The plug-in takes 6 dB off, so the pass band is at 0 dB near 4.5 and 3 dB up at 0.
- **Low notes sing differently:** at 100 Hz a filter is 44 cents higher against its dial than at 1 kHz, and 7 % quieter, because the amplifier takes its base currents from the ladder, which has little to give there.
- **The output stops a little past 8 V** either way.
- **With the cutoff below some 17 Hz a filter swings by itself,** slowly, even with RESPONSE at 0 and nothing at its input: at 5 Hz with the dial at 1. That isn't a fault of the plug-in. In ngspice the same parts begin to at 19 Hz. None of the patches goes there.
- **A fast sweep from a very low frequency thumps,** with nothing played: 0.7 V from 20 Hz to 1 kHz in 20 ms, because the ladder's capacitors rest at other volts for each frequency. A filter that comes in, or plays after silence, starts at rest where its dial and its column put it.

The ladder's columns share one current, so only their difference is calculated. Its input pair has enough gain in the loop to turn over between two samples; it charges its capacitor with the mean over the sample (`Circuit::switched`), or high notes would lock to whole samples. [Grid-E71's filter](gride71.md) is the same code with other values.

### The high-pass filters, part by part

Filters 5 to 8 play from the parts on drawing 32/01: the op-amp that adds up, both 3080s with their capacitors and followers, and the damping transistor with both diodes of its gate. The output op-amp is solved on its own, as nothing of it goes back; the transistors that make the frequency's current aren't in it.
ngspice (`scripts/synthi_highpass_circuit.py`) gives the same volts to 0.2 % of the peak with cutoffs up to 1 kHz ([F-670](findings.md#desk-e71-based-on-the-ems-synthi-100)). From that simulation, trimmed so that it sings at its dial of 1 kHz:

| RESPONSE | 0 | 2.5 | 4 | 4.5 | 4.8 | 5 | 5.2 | 6 | 8 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| Gain at the dial's frequency, dB | −4.5 | −4.4 | −4.0 | −3.4 | −1.5 | 5.8 | sings | sings | sings | sings |
| Singing, volts RMS at the output amplifier | – | – | – | – | – | – | 0.15 | 0.68 | 2.0 | 3.2 |

- **The formula before was already close,** within a few tenths of a decibel for what goes through. The circuit adds a steady offset from the 3080s' input currents, which grows with the frequency: 6 mV at 1 kHz, 60 at 10 kHz, 140 at 20 kHz.
- **Louder is a little lower:** from RESPONSE 5.2 to 10 the pitch falls by 14 cents.
- **An op-amp here** is a pair that charges a small capacitor, with an end to its volts (`Circuit::op_amp`): it amplifies up to 1 MHz, moves by 0.5 V a microsecond and stops at 10.5 V.

### The ring modulators, part by part

All of drawing 32/00/2 plays from its parts: a follower for each input, the four transistors that A turns, the pair that B moves, and the output transistor. [Grid-E71's](gride71.md#the-ring-modulator-part-by-part) is the same circuit with other values, and both play `crates/synth-dsp/src/matrix_ring.rs`. ngspice (`scripts/synthi_ring_circuit.py`) gives the same volts to 0.2 % of the peak, up to 8 V, and the same spectrum to 0.5 dB, up to 5 V ([F-674](findings.md#desk-e71-based-on-the-ems-synthi-100)).
From that simulation, with A at 1 kHz and B at 300 Hz, in decibels below their sum at 1.3 kHz:

| A and B, volts at the peak | A itself | B itself | 3A + B | A + 3B |
|---|---|---|---|---|
| 0.4 and 0.4 | −49 | −49 | −35 | −52 |
| 1 and 1 | −57 | −58 | −21 | −31 |
| 1.6 and 1.6 | −59 | −61 | −15 | −16 |
| 3 and 3 | −18 | −15 | −11 | −8 |
| 5 and 5 | −3 | 0 | −10 | −4 |
| 0.05 and 3 | −18 | +10 | −58 | −9 |

- **Turn B up past some 2 V and it stops being a ring modulator:** B's own tone comes out, and most at a quiet A. The pair's bases rest at 0 V and its collectors only 0.1 V above, so a loud B leaves it no volts, and it conducts straight through. The formula before stayed balanced at any level. An oscillator at full level gives at most 1.6 V, or 3 with its triangle leaned over; it takes that, two pins or a filter to get there.
- **Past that, how loud B comes out is an estimate,** to some 10 dB: it depends on how the chip's transistors conduct the wrong way round, for which a gain of 2 is assumed (with 0.1, B is 8 dB louder at 2.5 V and 5 dB at 3 V; with 20, 10 and 4 dB quieter), and the chip's substrate, which takes some of the current then, is left out.
- **It turns the sound over:** the output is −A × B, as the drawing has it, where the formula before gave +A × B. That matters where a ring modulator is mixed with what went into it, or fed back.
- **The output is lopsided when loud,** −5.4 against +6.6 V, because the output transistor shuts at one end.

### The wave shapers, part by part

What makes the sine and the triangle of the ramp (32/06) plays from its parts too, but not solved for every sample. From about 10 Hz up the wave depends only on where the ramp and SHAPE are. A test solves both circuits for 65 places of SHAPE, and `shapes_table.rs` keeps each wave at 57 heights of the ramp. `folded.rs` reads that
and puts the fold at its exact time between two samples. ngspice (`scripts/synthi_shapes_circuit.py`) gives the same waves: 24 moments of a cycle, at nine places of SHAPE, are within 1.1 % of the height in the middle ([F-678](findings.md#desk-e71-based-on-the-ems-synthi-100)).
From that simulation, without C52, with the formula's before in brackets. Harmonics are in decibels against the first with SHAPE at 5, and 1 is half the triangle's height there:

| SHAPE | 0 | 2.5 | 5 | 7.5 | 10 |
|---|---|---|---|---|---|
| Sine, first harmonic | −23 (−20) | −5 (−6) | 0 | −5 (−6) | −20 (−20) |
| Sine, second | −37 (−31) | −13 (−13) | −41 (none) | −12 (−13) | −31 (−31) |
| Sine, third | −39 (−31) | −20 (−20) | −36 (−36) | −20 (−20) | −34 (−31) |
| Triangle, half its height | 1.98 (2.00) | 1.31 (1.36) | 1 | 1.37 (1.36) | 2.14 (2.00) |
| Triangle, its steady voltage | +0.09 (0) | +0.01 (0) | 0 | −0.62 (0) | −0.67 (0) |

- **The formulas before were close.** The circuit isn't even, though: left and right of the middle differ, by 3 dB for the first harmonic and 6 dB for the second at the ends, and even in the middle a sine has a second harmonic, 41 dB down.
- **A triangle leaned to the right sits lower.** Used as a voltage it moves what it controls down as you turn SHAPE. The original has a stage that is meant to correct that, and it does so only on the left.
- **A capacitor at the sine's output** (C52, 4.7 nF) takes 0.7 dB at 8 kHz and 2 dB at 14 kHz. The triangle has none.

**Without a circuit drawing, and left as they were:** the sequencer's logic and converters, the springs' own data and the meters. The springs' range follows the specification's "useful" 30 Hz to 12 kHz: 2 dB and 7 dB
down there, against 1 kHz ([F-553](findings.md#desk-e71-based-on-the-ems-synthi-100)). How many decibels "useful" allows, and which tanks EMS bought, isn't known.

**Drawn, and left as they were on purpose,** because they would move saved patches or make playing late:

- The level knobs' laws, where the original has about 6 dB for each division of the dial, and the dial of oscillators 10 to 12. The scan and the specification disagree about that one by a factor of about 10.
- The pitch converter's zero, at 320 Hz and not middle C; the sequencer's clock scale.
- The keyboards' second voltage, which on the original comes about 24 ms late and swings both ways.
- The reverberations' overload, which depends on a coil that isn't given.

**Our choices inside the new circuits:**

- Both wave shapers have a resistor that EMS chose for each oscillator, without a value on the drawing. Here they are the usual values that make the waves most even with SHAPE in the middle: 22 kΩ to +12 V for the sine and 18 kΩ to −12 V for the triangle.
- The sine's diodes are HS1395, whose data we don't have; they are taken as usual small silicon ones. It is the sine's largest uncertainty: with diodes that conduct more suddenly, its third harmonic would be 30 dB down instead of 36.
- Both outputs drive a 10 kΩ trimmer on the level control's board (32/15), taken as half way. The steady voltage with SHAPE in the middle is taken away, as if by a trimmer; what SHAPE adds to it stays.
- Below about 10 Hz two capacitors of 50 µF follow the sine on the original, and it leans: at 1 Hz its second harmonic is 19 dB down. Here a slow sine has the same shape as a fast one. C62, 100 pF in the sine's amplifier, is left out too: 0.2 dB at 10 kHz.
- The high-pass filters' damping transistor shuts at 1 V, the least its maker allows, and singing starts exactly at the middle of RESPONSE, where a trimmer would put it.
- Their followers shut at 2.75 V, between the drawing's 2.5 and 3, and carry 6 mA at most, usual for the type; that only moves the pitch, which a trimmer sets so that a filter in full song is at its dial. The 3080s' current gain of 125 is from their data sheet.
- The ring modulators' trimmers PR10 and PR11 stand a little off their middles, so that 60 dB less of either input is left, as the specification says. PR9 and PR8 stand where the least is left of A's octave and of B's: in their middles, a volt at A would leave its octave 51 dB down. The current gains, 200 for the single transistors and 100 in the chips, are usual ones. The output transistor's sets how loud it is, which the level control takes up: 80 instead of 200 is 5 dB less and 500 is 3 dB more.
  Where the pair meets the four, 6 pF stand for the chips' own capacitance: they aren't heard, but hold what nothing else does when all are shut. The level control behind the output isn't drawn; 10 kΩ is assumed.
- The low-pass filters' gain trimmer PR12, which the VCS3 doesn't have, is taken to sit where the VCS3 has a fixed resistor, and to stand at 2 kΩ: there the singing is as pure as the specification's 3 %. Without it the filter couldn't sing at all.
- Their response transistor shuts at 3 V, the middle of the 2.5 to 3.5 noted beside it on the VCS3's sheet, and has 333 Ω when open, usual for its type. One that shuts anywhere from 1.5 to 5 V puts the start of singing anywhere from 5.4 to 5.9 on the knob.
- Their pitch trimmer is set so that a filter in full song is at its dial. Where it only just sings it is a semitone sharp, as in the circuit.
- Oscillators 10 to 12 are pulled into step as the others are. Solved with its parts, the drawing's circuit wouldn't do that with their larger capacitor, but the specification says that all twelve can.

## Order and loops

The modules run in one fixed order. What only moves other modules runs once for each sample of the host, the rest twice:

1. Once: keyboards, joysticks, random voltages, sequencer, followers, pitch to voltage, slew limiters, oscillators 10 to 12, envelopes.
2. Twice: oscillators 7 to 9, oscillators 1 to 6, noise, filters, octave bank, ring modulators, envelope signals, reverberation, channels.

A column fed from later in that order gets the volts of the step before, [as in Grid-E71](matrix.md#loops). Measured against the same patch at eight times the rate:

| Filter at | Singing alone | Just singing, with a high-pass filter's output added to its input |
|---|---|---|
| 300 Hz | in tune | 3 cents flat |
| 1 kHz | 1 cent sharp | 10 flat |
| 3 kHz | 4 sharp | 30 flat |

A row stops at 5 V, a keyboard's pitch and a slew limiter at 15 V, a column at 15 V, and a value that isn't a finite number becomes 0. Nothing sounds until a key, an envelope's button or RUN is touched, or the song starts a sequence that goes by it, and a loaded project or patch waits
for that again.

## Cost

`wires.rs` keeps a short list of pins for each column, and works out backwards from the channels, the sequencer and the displays which modules can be heard. In percent of one core of an M5 Pro at 48 kHz, engine only:

| Pins | Measured | Target |
|---|---|---|
| none | 0.5 | |
| the ten it starts with | 4.8 | 3 |
| one in every column, so that all modules run | 32 | 6 |
| every hole | 36 | 15 |

The figures are from before the solver's rounds got cheaper (F-1021); [what the whole plug-in takes now](circuit-solver.md#what-it-costs). The targets are from before the filters and ring modulators were solved part by part, which takes about 4 for each of filters 1 to 4 that is heard, 2 to 4 for each of 5 to 8, 7 to 8 with loud noise, and 2 to 5 for each ring modulator, 8 with the noise generators and 27 with noise of 5 V at both inputs; that is accepted for being the circuit. Of the patches made for it, Long Playing takes 9 with the whole plug-in around it. `cargo test --release -p deske71 cost -- --ignored --nocapture` measures it again.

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
