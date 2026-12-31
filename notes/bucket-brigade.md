# The delay chip

For whoever builds a flanger, a chorus or an echo with a bucket-brigade chip: [`bucket.rs`](../crates/synth-dsp/src/bucket.rs) in `synth-dsp`, what it does and doesn't do, and which units it is enough for.
[Flange-Eh78](flange-eh78.md) and [Chorus-Bo85](chorus-bo85.md) use it.

A bucket-brigade chip is a row of capacitors. At each tick of a clock every second one hands its charge to the next, so a sound comes out after half as many clock periods as there are stages. The clock sets the delay, and it also decides how high the chip can hear.

## How to use it

```rust
let mut chip = Buckets::<2>::new(&Chip::MN3007, rate);   // 2 channels on one clock
let wet = chip.out(clock_hz);                            // first: what comes out
chip.put(volts);                                         // then: what goes in
```

- **`out` comes before `put`,** and never depends on it. So the chip's output is a source for the circuit round it, and feedback needs no solving across the chip.
- **Volts are the chip's own,** round its best bias. `bias` moves it off, `hiss` adds its noise, `leak` its clock.
- **Run it at 84 kHz or more:** it passes what is below 0.21 of its rate. The clock may be far faster or slower than that, and may move at every sample.
- **The shortest delay is 12.5 samples,** 130 µs at 96 kHz. A faster clock counts as that one.
- **A clock that moves is heard 6 samples late,** 63 µs at 96 kHz. A steady delay is exact.
- **Filters, the feedback and the clock's oscillator are the pedal's,** each as a circuit or a formula of its own. For a compander round the chip there is [`compander.rs`](compander.md).

## What it does

| In the chip | Here | Checked against |
|---|---|---|
| It takes a sample at each tick, whatever the host's rate | the volts at that instant, from the 12 samples round it | theory: every fold and image within 0.05 dB, and nothing else above −90 dB |
| It holds each until the next | steps at the right instants, without what a host's rate can't hold | theory: the treble falls as sin(x)/x, within 0.05 dB |
| Each stage leaves a little charge behind, so treble gets lost | a blur over 4 samples, before the output | the data sheets' curves of gain by frequency |
| Loud sounds bend, and then clip | one curve for all stages, where a sound goes in | the data sheets' curves of distortion, within 4 to 14 % on average. The worst point: the SAD1024 at 0.354 V rms has 0.60 % where its sheet has 0.45, below the 1 % that the sheet calls its limit; all others are within 11 % |
| The clock runs behind or ahead as it is swept | each sample keeps its place in the row | theory, for a clock that speeds up steadily: the error is 73 dB below a tone of 1 kHz |
| Noise | white, as loud in each of the clock's samples | the MN3007's curve of noise by clock; the others go by one number, and the SAD1024's is assumed |

**What it leaves out:** the gain that some chips lose at a fast clock, about 2 dB for the MN3207 at 1 MHz and 2.5 for the MN3204 at 700 kHz by their sheets; that a chip loses charge while it holds it, which would show at clocks below the sheets' lowest; that the loss of treble depends on how loud a sound is; and what a real clock's edges do.

The idea of going from the host's samples to the clock's and back without an intermediate rate is Holters and Parker's ([DAFx 2018](https://www.hsu-hh.de/ant/wp-content/uploads/sites/699/2018/09/Holters-Parker-2018-A-Combined-Model-for-a-Bucket-Brigade-Device-and-its-Input-and-Output-Filters.pdf)). They use the pedal's own filters for it; ours are fixed, so the pedal's can be any circuit. What to model beside the delay is from Raffel and Smith ([DAFx 2010](https://colinraffel.com/publications/dafx2010practical.pdf)). No code is from either.

## The chips

| | Stages | Gain | Clips at | Treble lost at half the clock, beside the hold's 3.9 dB | From |
|---|---|---|---|---|---|
| SAD1024, one half | 512 | 1.25 behind 900 Ω | 1.9 V | 7 dB at 1 MHz; 1.1 at 35 kHz is assumed | [data sheet](https://web.archive.org/web/2012id_/http://www.pmerecords.com/Docs/Archer_SAD-1024_Tech_Data.pdf) |
| MN3007, 15 V | 1024 | 1.04 | 3.3 V | 1.7 dB | [data sheet](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3007.pdf) |
| MN3005, 15 V | 4096 | 1.13 | 2.5 V | 1.9 dB | [data sheet](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3005.pdf) |
| MN3207, 5 V | 1024 | 1.2 | 1.0 V | 2.3 dB | [data sheet](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3207.pdf) |
| MN3204, 5 V | 512 | 1.01 | 1.4 V | 1.4 dB | [data sheet](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3204.pdf) |

**A pedal with another supply clips elsewhere.** The MN3207's sheet lets twice the level in at 10 V as at 5; the others give no such curve. Give the pedal's chip its own `window`: `Chip { window: 1.9, ..Chip::MN3207 }`.
Another chip needs seven numbers from its sheet.

## What other units need

Everything here is a chip that the block has, a circuit that is linear or that [the solver](circuit-solver.md) knows, and a slow oscillator. Only the DC-2 is built. "Seen" is what the drawing shows; [the list of effects](next-effects.md) has the drawings.

| Unit | Chip | What else | Only values and wiring? |
|---|---|---|---|
| Boss CE-2 | not named on the drawing; a [description](https://electrosmash.com/posts/boss-ce2-analysis/) has an MN3007, here at 9 V | three transistors as followers, two op-amps, a triangle | yes, but for the chip's window at 9 V |
| Electro-Harmonix Small Clone | MN3007 in the clone | op-amps, a triangle | yes, but for the window |
| Ibanez CS-9 | seen: MN3207 | followers, op-amps, two outputs, and a gate that a level detector closes | yes, and the gate |
| Boss BF-2 | MN3207 in the clone | feedback, a triangle | yes |
| Boss CE-3 | MN3207 | two outputs | yes |
| Boss DC-2 | seen: two MN3207, their clocks moved in opposite directions | half an NE570 before the chips, and one half after each | built: [Chorus-Bo85](chorus-bo85.md) |
| Roland Dimension D | two MN3007 | an NE570 for each side | [nearly](#the-three-with-a-compander) |
| MXR 117 | SAD1024; the clone has an MN3007 | feedback, a wider sweep | yes |
| A/DA Flanger | SAD1024 | feedback, a very wide sweep, a threshold | probably; its shortest delay isn't checked against the block's |
| Boss CE-1 | MN3002 | a preamplifier | needs the MN3002's numbers |
| Boss DM-2 | MN3005, from serial number 182000 an MN3205 | feedback, an NE570 | [nearly](#the-three-with-a-compander) |
| Electro-Harmonix Deluxe Memory Man | two MN3005 in a row | feedback, an NE570 | [nearly](#the-three-with-a-compander) |

### The three with a compander

[The compander](compander.md) and what Chorus-Bo85 has are enough for these, but for:

| Unit | From | Still needed |
|---|---|---|
| Dimension D | [service notes](https://archive.org/details/roland_SDD-320_SERVICE_NOTES) | its filters, and the level and sign of each path into the outputs, read from the drawing; what the fourth mode adds; the MN3007's window at its supply. Its delays and speeds are printed, so its clock needs no guessing, as Chorus-Bo85's does |
| Boss DM-2 | [service notes](https://archive.org/details/lost_manuals_Boss--DM-2--service--ID10964), both editions | the chip's window at 8 V, where our MN3005 is one at 15 V, or the MN3205's numbers from its sheet; feedback round chip and compander, whose clipping keeps it from running away; the clock, which the notes set to 6.8 kHz at its slowest. That is 300 ms, and the chip then hears nothing above 3.4 kHz |
| Deluxe Memory Man | a clone's [document](https://madbeanpedals.com/projects/_folders/Delay/pdf/TotalRecall24.pdf) | an input stage that is overdriven on purpose; the second chip fed by the first at the same clock, which `Buckets` can do in two; its clock, a CD4047, and the slow oscillator that moves it; feedback. The clone runs at 15 V, as the MN3005's sheet does |

Both echoes go round and round through the compander, so its errors add up from repeat to repeat. That hasn't been tried.
