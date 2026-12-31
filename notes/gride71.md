# Grid-E71's circuits

For whoever changes Grid-E71's sound. How to play it is in [its manual](../plugins/gride71/README.md), how its pins and loops work in [matrix.md](matrix.md), and where its numbers come from in
[the findings](findings.md#grid-e71-based-on-the-ems-synthi-a).

EMS's drawings for the VCS3 are in [YuSynth's scan](http://yusynth.net/VCS3/EMS-VCS3-schema.pdf). The Synthi A has the same circuits in a case of its own.

| Module | Page of the scan | Here |
|---|---|---|
| Filter: the sound's way | 6 | from its parts |
| Filter: how knob and column set its frequency | 6 | a formula, and C31 |
| Oscillators 1, 2 and 3 | 1, 2, 3 | formulas |
| Noise | 4 | a formula |
| Envelope shaper | 5 | a formula |
| Ring modulator | 7 | a formula |
| Reverberation | 9 | a formula |
| Output channels | 10 | formulas |

## The filter, part by part

A ladder of diodes with four equal capacitors, an amplifier of five transistors across its top, and part of what that puts out fed back past the response transistor, which RESPONSE shuts. All of it is solved together for every sample by [`Steps`](circuit-solver.md).
Desk-E71's filters 1 to 4 are the same circuit with other values, so both play `crates/synth-dsp/src/matrix_filter.rs`; `Parts` in `plugins/gride71/src/filter.rs` has the VCS3's.

An independent simulation in ngspice (`scripts/vcs3_filter_circuit.py`) gives the same volts to 0.5 % of the peak, and singing the same pitch to 0.2 % up to 1 kHz ([F-693](findings.md#grid-e71-based-on-the-ems-synthi-a)). It rests within 0.4 V of the voltages printed on the sheet, but for Q23's base, which is 0.7 V lower.
From that simulation, with a small sound and the cutoff at 1 kHz:

| RESPONSE | 0 | 1 | 2 | 3 | 4 | 4.5 | 5 | 5.2 | 5.4 | 5.5 | 5.75 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Gain at 50 Hz, dB | 21.0 | 19.8 | 18.3 | 16.5 | 14.1 | 12.5 | 10.4 | 9.4 | 8.3 | 7.7 | sings |
| Gain at the cutoff, dB | 7.9 | 8.1 | 8.5 | 9.2 | 10.5 | 11.7 | 14.1 | 15.8 | 18.6 | 20.9 | sings |

- **RESPONSE does most between 4 and 6.5.** Singing begins between 5.6 and 5.75 and is full by 6.7, at 0.59 V RMS.
- **The filter makes sounds louder,** by 21 dB at RESPONSE 0 and 8 dB just before it sings, so LEVEL belongs lower than before. With 8 V in, it stops at −5.9 and +7.4 V.
- **It doesn't sing quite at its dial:** trimmed at 262 Hz, it is 40 to 60 cents flat from 500 Hz to 5 kHz, and sharp lower down, by more than a semitone at 100 Hz and nearly five at 33 Hz. R288, a megohm from the input pair to earth, gives the ladder about 1.3 µA of its own, a tenth of what a note of 100 Hz asks for and a third at 33 Hz. At 10 kHz the plug-in is some 34 cents sharper than the simulation.
- **Its frequency follows slowly.** C31 sits behind some 900 ohms where knob and column meet, so a voltage gets two thirds of the way in 9 ms, and a tone in that column hardly moves the filter. Its value is faded on the scan and reads like 10 µF, which is what Yves Usson
  [names for this capacitor](https://electro-music.org/forum/topic-24482.html). He has seen a second drawing with it elsewhere and thinks its place a mistake; PIN Electronics describes [a switch that takes it out](https://pinelectronics.com/2012/12/19/slewunslew-filter-mod/). We follow the sheet.
- **A fast sweep from a very low frequency thumps,** as in [Desk-E71](deske71.md#the-low-pass-filters-part-by-part).

**Assumed, because the sheet doesn't say:** the response transistor carries 4.5 mA and shuts at 3 V, the middle of the sheet's "2.5–3.5"; current gains of 200 in the ladder and 400 in the amplifier's first pair; an Early voltage of 100 V; and that a pin's 2.7 kΩ weakens a sound by 2 dB at the filter's input, however many pins there are.
Another response transistor moves the place where singing begins.
