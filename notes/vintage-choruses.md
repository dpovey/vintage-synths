# Vintage choruses: what each one can be matched to

For building effect plug-ins based on classic choruses. Checked on 28 Dec 2026, the CE-1 on 30 Dec. Only the Juno-60's and the
Solina's have been matched to recordings. The Dimension D and the CE-2 are built from their circuits: [Chorus-R79](chorus-r79.md), [Chorus-Bo79](chorus-bo79.md).

| Based on | Delays | Sweep | Can be matched to |
|---|---|---|---|
| Juno-60 | measured (F-31) | measured (F-31) | recordings of a real unit, already used |
| Roland Dimension D (SDD-320) | in the service notes, for each mode | in the service notes, for each mode | the service notes; no recording we may use found |
| Boss CE-1 | 1.28 to 4.1 ms, from the factory schematic | 0.42 to 3.08 Hz chorus, 3.08 to 11.1 Hz vibrato, second-hand | the factory schematic; no recording found |
| Boss CE-2 | 4.7 ms with DEPTH down, by one owner's measurement of the clock; 4.0 to 5.1 with it at noon | 0.3 to 3.5 Hz, second-hand | the factory schematic and that clock; no recording found |
| ARP Solina ensemble | sweeps measured (F-119); middle, 1.88 ms, solved from the circuit (F-840) | measured (F-119) | the service manual and recordings of a real unit, already used |
| Boss CE-3 | MN3207, 1024 stages; delay not worked out | one sweep in 3 s to 0.27 s, ± 20 % | recordings of a real pedal with the dry notes, CC BY 4.0 |

## Dimension D

From the [service notes](https://archive.org/details/roland_SDD-320_SERVICE_NOTES), read from the scanned pages. The site's own text
version misreads mode 1 as starting at 5 ms.

| Mode | Delay | One sweep | LFO, peak to peak |
|---|---|---|---|
| 1 | 8 to 12 ms | 4 s | 6.8 V |
| 2 | 5 to 10 ms | 4 s | 6.8 V |
| 3 | 6 to 9 ms | 2 s | 4.4 V |
| 4 | 6 to 9 ms | 2 s | 4.4 V |

- The LFO is a triangle. One side gets it inverted, so the two delays move in opposite directions.
- Each side has a 1024-stage MN3007 delay chip between the halves of an NE570 compander, with filters before and after.
- Each side's delayed signal also goes to the other side. In mode 4 more of a negative copy is added; this is what sets it
  apart from mode 3.
- The filters, and the level and polarity of each path: [Chorus-R79](chorus-r79.md#which-way-up).

## CE-1

From the factory schematic ([one version](https://generalguitargadgets.com/wp-content/uploads/BossCE-1v1.gif), [another](https://generalguitargadgets.com/wp-content/uploads/BossCE-1v2.gif), not compared with it), which marks the signal at 14 points:

- A 512-stage MN3002 delay chip. Its clock's period is marked 5 to 16 µs, 200 to 62.5 kHz, so the delay is 1.28 to 4.1 ms.
- The oscillator is marked as a triangle at CHORUS and a rounded wave at VIBRATO.
- Stereo is dry on one output and delayed on the other.
- Still to work out from it: the filters before and after the chip, the oscillator's rates, and how the delay follows it.

The rates in the table are what [Coral Ensemble](https://github.com/dataforte-audio/coral-ensemble) says the December 1976 service notes give. Its delay, 1.28 to 4.27 ms, agrees with the schematic. Its licence is not a standard one, so use its facts and not its code.

## Solina ensemble

Three delay lines, each moved by a slow and a fast sweep together, the three lines about a third of a turn apart. There is no dry
sound. Built as `crates/synth-dsp/src/ensemble.rs`; the figures and their evidence are in F-119 of [the findings](findings.md).

| | Rate | Delay moves by | Line 2 and 3 against line 1 |
|---|---|---|---|
| Slow | 0.725 Hz | ±619 µs | +123° and -114° |
| Fast | 6.28 Hz | ±217 µs | +144° and -113° |

The angles are not exact thirds because the original makes its sweeps from filtered square waves. Jürgen Haible, whose
[description](https://github.com/jpcima/ensemble-chorus/blob/master/reference/triple_chorus/triple_chorus.html) gave the layout, thinks this
may be part of its sound.

Two trimmers set the rates, so units differ: the circuit allows 0.61 to 0.95 Hz and 5.36 to 7.79 Hz.

[How the original works](../learn/stringa74/article.html) draws and solves all of it. There the sweeps come out at ±629 and ±243 µs, and the phases at 124 and −118° and at 133 and −115°.

## CE-3

[EGFxSet](https://zenodo.org/records/7044411) has electric guitar notes played dry and through a real CE-3 pedal. We have not
downloaded it or checked its settings. It would be the first measured pedal, if a CE-3 is wanted.

[Boss's service notes](https://archive.org/details/lost_manuals_Boss--CE-3--service--ID10972) of October 1982 have its schematic, with values, and the sweep's slowest and fastest times.
