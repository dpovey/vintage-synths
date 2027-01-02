# The delay chip

For whoever builds a flanger, a chorus or an echo with a bucket-brigade chip: [`bucket.rs`](../crates/synth-dsp/src/bucket.rs) in `synth-dsp`, what it does and doesn't do, and which units it is enough for.
[Flange-Eh78](flange-eh78.md), [Chorus-Bo79](chorus-bo79.md), [Chorus-Bo85](chorus-bo85.md), [Chorus-R79](chorus-r79.md), [Echo-Eh78](echo-eh78.md), [Echo-Bo81](echo-bo81.md) and [Flange-An79](flange-an79.md) use it.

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
| Each stage leaves a little charge behind, so treble gets lost | a blur over 4 samples, before the output; for the MN3205, whose treble falls early and then stays, a slow pole beside it | the data sheets' curves of gain by frequency |
| Loud sounds bend, and then clip | one curve for all stages, where a sound goes in | the data sheets' curves of distortion, within 4 to 14 % on average. The worst point: the SAD1024 at 0.354 V rms has 0.60 % where its sheet has 0.45, below the 1 % that the sheet calls its limit; all others are within 11 %. The MN3010's curve has a hump that ours lacks: 29 % too little at 0.7 V rms and 25 too much at 1 V, half as much as its 0.46 % at 0.5 V, and within 15 % at 2 and 2.2 V |
| The clock runs behind or ahead as it is swept | each sample keeps its place in the row | theory, for a clock that speeds up steadily: the error is 73 dB below a tone of 1 kHz |
| Noise | white, as loud in each of the clock's samples | the MN3007's curve of noise by clock; the others go by one number, and the SAD1024's is assumed |

**What it leaves out:** the gain that some chips lose at a fast clock, about 2 dB for the MN3207 at 1 MHz and 2.5 for the MN3204 at 700 kHz by their sheets; that a chip loses charge while it holds it, which would show at clocks below the sheets' lowest; that the loss of treble depends on how loud a sound is; and what a real clock's edges do.

The idea of going from the host's samples to the clock's and back without an intermediate rate is Holters and Parker's ([DAFx 2018](https://www.hsu-hh.de/ant/wp-content/uploads/sites/699/2018/09/Holters-Parker-2018-A-Combined-Model-for-a-Bucket-Brigade-Device-and-its-Input-and-Output-Filters.pdf)). They use the pedal's own filters for it; ours are fixed, so the pedal's can be any circuit. What to model beside the delay is from Raffel and Smith ([DAFx 2010](https://colinraffel.com/publications/dafx2010practical.pdf)). No code is from either.

## The chips

| | Stages | Gain | Clips at | Treble lost at half the clock, beside the hold's 3.9 dB | From |
|---|---|---|---|---|---|
| SAD1024, one half | 512 | 1.25 behind 900 Ω | 1.9 V | 7 dB at 1 MHz; 1.1 at 35 kHz is assumed | [data sheet](https://web.archive.org/web/2012id_/http://www.pmerecords.com/Docs/Archer_SAD-1024_Tech_Data.pdf) |
| MN3007, 15 V | 1024 | 1.04 | 3.3 V | 1.7 dB | [data sheet](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3007.pdf) |
| MN3010, 15 V, its two rows taking turns | 2 x 512 | 0.88 behind 32 kΩ | 3.35 V | 0.7 dB at half a row's clock | [data sheet](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3010.pdf) |
| MN3005, 15 V | 4096 | 1.13 | 2.5 V | 1.9 dB | [data sheet](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3005.pdf) |
| MN3207, 5 V | 1024 | 1.2 | 1.0 V | 2.3 dB | [data sheet](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3207.pdf) |
| MN3204, 5 V | 512 | 1.01 | 1.4 V | 1.4 dB | [data sheet](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3204.pdf) |
| MN3205, 5 V | 4096 | 1.11 | 0.9 V | 2.8 dB, most of it below a third of that | [data sheet](https://www.experimentalistsanonymous.com/diy/Datasheets/MN3205.pdf); [at 9 V](echo-bo81.md#the-chip-on-a-battery) |

**Two rows that take turns** (`twin: true`, the MN3010): both get the same sound, each on the other half of the clock, and their outputs are mixed. The clock that `out` wants is then the two rows' together, and the delay is 512 of its periods. Mixed, the rows have the treble of one,
and what one folds back at a row's clock the other cancels: with rows at 20 kHz, 14 kHz comes back at 6 kHz 1.2 dB below itself from one row, and 128 dB below from two. Real rows aren't that alike, so a real chip leaves more; no source says how much.
The MN3010's sheet allows a row 100 kHz, and its curve of gain ends at 200, where 1.4 dB are lost. The A/DA Flanger runs it at 650, so its loss there is [assumed](flange-an79.md#the-delay-chip).

**A pedal with another supply clips elsewhere.** The MN3207's sheet lets twice the level in at 10 V as at 5; the others give no such curve. Give the pedal's chip its own `window`: `Chip { window: 1.9, ..Chip::MN3207 }`.
Another chip needs seven numbers from its sheet.

## What other units need

Everything here is a chip that the block has, a circuit that is linear or that [the solver](circuit-solver.md) knows, and a slow oscillator. The DC-2, the Dimension D, the Deluxe Memory Man, the DM-2, the CE-2 and the A/DA Flanger are built. "Seen" is what the drawing shows; [the list of effects](next-effects.md) has the drawings.

| Unit | Chip | What else | Only values and wiring? |
|---|---|---|---|
| Boss CE-2 | not named on the drawing; a [description](https://electrosmash.com/posts/boss-ce2-analysis/) has an MN3007, here at 9 V | three transistors as followers, two op-amps, a triangle | built: [Chorus-Bo79](chorus-bo79.md). The chip's window at 9 V is assumed |
| Electro-Harmonix Small Clone | MN3007 in the clone | op-amps, a triangle | yes, but for the window |
| Ibanez CS-9 | seen: MN3207 | followers, op-amps, two outputs, and a gate that a level detector closes | yes, and the gate |
| Boss BF-2 | MN3207 in the clone | feedback, a triangle | yes |
| Boss CE-3 | MN3207 | two outputs | yes |
| Boss DC-2 | seen: two MN3207, their clocks moved in opposite directions | half an NE570 before the chips, and one half after each | built: [Chorus-Bo85](chorus-bo85.md) |
| Roland Dimension D | seen: two MN3007, their clocks moved in opposite directions | an NE570 for each side | built: [Chorus-R79](chorus-r79.md) |
| MXR 117 | SAD1024; the clone has an MN3007 | feedback, a wider sweep | yes |
| A/DA Flanger | seen: MN3010 on both of the maker's drawings; the first units, of 1977 and 1978, had an SAD1024A | feedback, a very wide sweep, a threshold | built: [Flange-An79](flange-an79.md) |
| Boss CE-1 | MN3002 | a preamplifier | needs the MN3002's numbers |
| Boss DM-2 | MN3005, from serial number 182000 an MN3205 | feedback, an NE570 | built: [Echo-Bo81](echo-bo81.md) |
| Electro-Harmonix Deluxe Memory Man | seen: two MN3005 in a row | feedback, an NE570, a chorus | built: [Echo-Eh78](echo-eh78.md) |

### An echo's errors add up

An echo goes round and round through the compander, so its errors add up. In Echo-Eh78 eight repeats stay within 2 dB of ngspice's. Two chips in a row on one clock, with nothing between them, are one chip with twice the stages and the spill of both.
