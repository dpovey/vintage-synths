# The compander

For whoever builds a chorus, an echo or a tape noise reducer with an NE570, NE571 or SA571: [`compander.rs`](../crates/synth-dsp/src/compander.rs) in `synth-dsp`, how near it comes to the data sheet, and what it leaves out.
[Chorus-Bo85](chorus-bo85.md), [Chorus-R79](chorus-r79.md), [Echo-Eh78](echo-eh78.md) and [Echo-Bo81](echo-bo81.md) use it.

A noisy delay hisses all the time, and a quiet sound doesn't cover it. So a compressor first makes quiet sounds louder, into half as many decibels, and an expander after the delay turns all of it down again by as much. The hiss goes down with it.
One chip has two halves, and each half can be either. Each has a rectifier that listens to the louder side's level, a capacitor that averages it, a cell whose gain follows that average, and an amplifier.

## How to use it

```rust
let parts = Parts { rectifier: 0.47e-6, ..Parts::default() };     // the capacitors, the offset, the supply's ends
let (mut before, mut after) = (Compressor::new(&parts, rate), Expander::new(&parts, rate));
let small = before.process(volts);                                // or `beside`, with a pedal's own parts round the amplifier
let sound = after.process(small);
```

- **Volts count.** 0 dBm, 775 mV rms, is where both leave a sound as loud as it was. Ten decibels below that come out of the compressor as five.
- **Both turn the sound over,** as the chip does, so the two in a row don't.
- **`Parts`** is what the drawing shows: the capacitor at the rectifier, the input's, and the compressor's two resistors and capacitor that hold it at rest.
- **`offset`** bends the sound. Its default gives the data sheet's typical 0.3 %; 0 is a chip that was trimmed.
- **`rails`** is how far the amplifier gets from its rest, for the pedal's supply. The default, −2 and +5 V, assumes 9 V and an amplifier that stops 1 V from either end.
- **`Compressor::beside`** takes whatever else a pedal has between the amplifier's output and its input, as amperes by volts.
- At 96 kHz a compressor takes 0.4 to 1.0 % of a core of an M5 Pro, and an expander 0.2 %.

## What it does, against the makers' curves

Sources: ON Semiconductor's [data sheet](https://www.onsemi.com/download/data-sheet/pdf/ne570-d.pdf) and its application note [AND8159](https://onsemi.com/pub/Collateral/AND8159-D.PDF). The curves were read off the drawings by eye, to about 0.05 dB in the first row and 0.3 dB in the one of gain by time.

| In the chip | Here | Curve | Its worst point |
|---|---|---|---|
| 1 dB before the delay for 2 dB outside it | the circuit | data sheet, figure 2, −40 to +5 dBm | expander 0.14 dB low at +5 dBm; compressor 0.07 dB high there |
| The rectifier draws a little current of its own, and gives out at the top | 45 nA inside the rectifying; a curve and an end at the top | data sheet, figure 10, −59 to +14 dBm | 0.08 dB, at −59 dBm |
| so in silence the gain doesn't fall for ever | follows from it | AND8159, figure 8, −60 to −90 dBm | 1.2 dB high, at −60 and −90 dBm |
| The averaging gets slower as a sound gets quieter, since two diodes are in its way | the diodes are in it | AND8159, figures 10 and 11: the time to half the way after a step of 12 dB | up: 0.18 time constants for 0.15. Down: 0.76 for 0.68 |
| | | AND8159, figure 9: gain by time after steps of 10, 20 and 30 dB | 6 dB, after a fall of 30 dB: [see below](#where-the-makers-curves-disagree) |
| Ripple left by the averaging bends low notes | follows from it | AND8159: 0.2 % at 1 kHz with 1 µF, 2 % at 100 Hz | 0.22 and 2.2 % |
| Millivolts between the cell's two pairs add a second harmonic | two pairs of transistors with that offset | data sheet, figure 13, 1 to 5 mV, −6 to +6 dBm | 0.19 % for 0.17, 1 mV at −6 dBm; all others are high by about as much |
| The same millivolts let a change of gain through | follows from it | data sheet: 90 mV from silence to 0 dBm, typically | 45 mV |
| The cell takes 140 µA either way, 2.8 V, and no more | the same | data sheet: +8 dBm | |
| The amplifier is slow, so a compressor at high gain loses treble | 1 MHz | the data sheet gives 1 MHz | after both halves, 8 kHz at −50 dBm is 2.1 dB down |

**Against ngspice,** with the transistors of the cell and typed apart from ours ([`compander_circuit.py`](../scripts/compander_circuit.py)): ten tones from −40 to +6 dBm agree in level within 0.1 %, and in their second and third harmonics within 1 dB; four steps of 20 and 40 dB agree within 4 % at every moment from the first wave to 25 ms.

### Where the makers' curves disagree

After a fall of 30 dB, figure 9 of AND8159 has the gain at −4 dB after one time constant and −19.5 dB after five. The formula on page 3 of the data sheet, a plain decay with a time constant of 10 k × C, gives −8.2 and −28 dB, and this block −7.5 and −24. AND8159 has the same time constant in words. With a capacitor 1.4 times as large the block follows the whole figure within 2.2 dB, steps up and down alike.
Figures 10 and 11 of AND8159 go the other way: they are a little faster than the block. The block keeps the data sheet's time constant with the capacitor as it is marked, and the diodes that AND8159 describes.

## What it leaves out

- the chip's own noise, 20 µV at the expander's output by the data sheet. A delay chip's hiss is louder;
- the rectifier's fall above 100 kHz, and its two transistors' unequal gain, 0.13 dB;
- how much one chip differs from another: 1 dB in the level where both halves leave a sound alone;
- the amplifier's slew of 0.5 V/µs, which only an expander at its loudest above 16 kHz would reach;
- temperature.
