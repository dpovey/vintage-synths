# Bass-R81: how it is made

For whoever changes [Bass-R81](../plugins/bassr81/README.md), the synth based on the Roland TB-303 (1981). All of its sound comes from the original's circuit, solved as it plays.
The [diagram](circuit-solver-flow.html) shows the filter in pieces (download it and open it in a browser).

## Sources

| Source | Gives |
|---|---|
| Roland, TB-303 service notes, 19 February 1982, p. 5 | the drawing, with part numbers and values; how the trimmers are set |
| [Tim Stinchcombe](https://www.timstinchcombe.co.uk/index.php?pge=diode) | the filter's drawing with values, and its formula |
| [Robin Whittle](https://www.firstpr.com.au/rwi/dfish/303-unique.html) | what the accent, the slide and the gate do on real units |
| [Recordings](recordings.md#bass-r81-and-the-tb-303) of two units | what the drawing leaves open |

## From the key to the socket

The parts, their values and how they are joined are in [`circuits/bassr81`](../circuits/README.md), one list for each of the article's five drawings. The files below read them.

| Piece | Original | File in `plugins/bassr81/src/circuits/` | Solved at |
|---|---|---|---|
| Gate, trigger, envelope, accent, cutoff, volume's envelope | Q31, Q32, Q36 to Q41, Q9 to Q11 | `control.rs`: one circuit | the host's rate |
| Saw | Q24 to Q27 and C33 | `oscillator.rs`: C33 by its law, see below | exact, at any rate |
| Follower and square | Q28, Q8 | `oscillator.rs` | 350 kHz or more |
| Filter | Q12 to Q23, six of them wired as diodes | `synth_dsp::bass_filter::Loaded` | twice the host's rate; eight times in a bounce |
| Volume and output | BA662A, Q33, Q34 | `amplifier.rs` | the same |

Each circuit's sums are written out as Rust in a `_code.rs` file, which takes a third of the time of the solver's lists. After a change to a circuit, `WRITE=1 cargo test --release -p bassr81 -p synth-dsp the_code_is_that_of_the` writes them again; a test fails if they are old.

**The saw's reset isn't solved as it plays.** Two transistors switch each other on within a microsecond, and the solver missed samples there. ngspice solves the whole oscillator instead, and the plug-in takes C33's top, bottom and rise from it: they are the same from C1 to C4 within 5 mV.

## Where a part or a value isn't the drawing's

| What | Drawing | Ours | Why |
|---|---|---|---|
| C62, the envelope's capacitor | 1 µF | 1.2 µF | With 1 µF the shortest decay takes 168 ms to a tenth. The same service notes say 200, and an accent on a recording lasts longer still. 1.2 µF gives 200 |
| BA662A's control pin | the chip's inside isn't drawn | two junctions | It decides how a note opens, and the recording tells the two apart, see below |
| TM3, sets the cutoff | a trimmer | 92 kΩ | 500 Hz with CUT OFF FREQ in the middle, as the service notes ask. ngspice needs 94: 2 stand for Q11's Early effect, which ours leaves out |
| TM5, sets the octaves | a trimmer | octaves 1.3 cents wide | the least error from C1 to C4: ngspice's oscillator is then 2 to 3 cents sharp throughout. Ours is that less its error at A2: within 1 cent up to C4, 3.6 flat from C5 |
| Transistors | types only | gain 210, Early voltage 100 V | typical; no data for the originals was found |

**One junction or two.** The BA662A is Rohm's own chip, and no source found shows its inside. After Q32 has emptied C42, transistor Q31 passes nothing on until C42 is charged past the control pin's own voltage. With one junction there, a note is almost at its full height a millisecond after it starts;
with two it takes several. Each millisecond of a note's start, as a share of the same place in a later cycle, averaged over the notes of a square:

| ms after the start | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| TB-303, 163 notes | 0.36 | 0.52 | 0.60 | 0.68 | 0.71 | 0.76 | 0.83 | 0.92 |
| Two junctions | 0.40 | 0.54 | 0.62 | 0.68 | 0.76 | 0.70 | 0.81 | 0.87 |
| One junction | 0.78 | 0.88 | 0.90 | 0.93 | 0.91 | 0.97 | – | – |

A second measurement agrees. An accent doesn't wait for C42, so it starts before the plain notes on either side: by 7.3 ms on the same TB-303 (68 accents, its owner turning ACCENT), by 5.7 to 8.8 ms in ours with ACCENT at 7 to 10, and by 4.5 to 5.6 ms with one junction.

## When a note starts

**A plain note is heard about 15 ms after its key or step, an accented one after about 9.** C72 delays the gate, and then Q31 waits for C42. The formula up to 0.3.0 answered within 1 ms. The original's sequencer adds 4 ms more, which ours leaves out. The plug-in reports 15 ms to the host as its latency, between the moments when a plain note is at a tenth (12 to 14 ms) and at half (15 to 17) of its height, so in a song that plays back plain notes fall on the beat, and accents about 6 ms before it. REPORT LATENCY turns that off: the pattern then lies behind drums that are exactly on the beat, as the original does. The host hears of the switch when the synth next renders, so in one that leaves idle tracks out the first notes after it can still be lined up the old way. The app's "ms from key to sound" leaves the 15 ms out while the switch is off.

**An accent after a long rest starts with a short burst.** At ACCENT's top it lasts about 1 ms and reaches a fifth of the note's height, with a gap of 6 ms after it: the accent arrives at IC15 before Q32 has emptied C42. The drawing does it in ngspice too. In the recording, where accents and plain notes alternate, none can be seen above half a percent, and ours has little there either, so whether a real unit does it after a rest is open.

## Checked against ngspice

[`scripts/tb303.py`](../scripts/tb303.py) solves the same drawing in ngspice, which shares no code with the plug-in, and compares eight notes from C33 to the socket, from 2 to 4 ms after the key on.

| | Within |
|---|---|
| Level at the socket, seven notes | 0.08 dB; what is left is 20 to 44 dB below the sound |
| Level, an accent at full resonance | 0.45 dB; what is left is 12 dB below |
| Cutoff | 4 cents, 18 with ENV MOD high |
| Current into the volume's control | 3 % |

The accent at full resonance is as far off as two TB-303s may be from each other: in ngspice alone, transistors with a gain of 250 for 210 move it by the same 0.45 dB and leave the same 12 dB.

## Limits

- **Above C5** the drawn oscillator stops in ngspice, by an amount that depends on stray capacitance the drawing doesn't give. Ours plays on, with the saw's law as it is at C5. The original's own notes end at C4, or G4 with TUNING at its highest.
- **Above C6 the square folds back more:** −54 dB at 1.66 kHz, where it is below −60 dB up to 587 Hz.
- **C54 is charged at each key,** so that one struck right after another still triggers. The original's sequencer always leaves enough time.
- **The keyboard's velocity, the pitch wheel and the plug-in's effects** are ours. The original's gate comes 4 ms after its clock; ours comes on the step, and the circuit's own delay follows.

## What it costs

On an M5 Pro at 48 kHz, one core, on a busy Mac: 8 % while it plays, 1.5 % silent (F-1021). With the formula of 0.3.0 it was about 1 %.
