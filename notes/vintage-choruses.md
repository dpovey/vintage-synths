# Vintage choruses: what each one can be matched to

For building effect plug-ins based on classic choruses. Checked on 28 Dec 2026. Only the Juno-60's has been matched to a
recording.

| Based on | Delays | Sweep | Can be matched to |
|---|---|---|---|
| Juno-60 | measured (F-31) | measured (F-31) | recordings of a real unit, already used |
| Roland Dimension D (SDD-320) | in the service notes, for each mode | in the service notes, for each mode | the service notes; no recording we may use found |
| Boss CE-1 | 1.28 to 4.27 ms, second-hand | 0.42 to 3.08 Hz chorus, 3.08 to 11.1 Hz vibrato, second-hand | an open project's account of the service notes; no recording found |
| ARP Solina ensemble | not found | layout known, rates not found | a technical description only |
| Boss CE-3 | not looked for | not looked for | recordings of a real pedal with the dry notes, CC BY 4.0 |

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
- Still to work out from the schematic: the filters, and the level and polarity of each path.

## CE-1

The figures above are what [Coral Ensemble](https://github.com/dataforte-audio/coral-ensemble) says the December 1976 service notes
give: a 512-stage MN3002 clocked at 60 to 200 kHz, a triangle for chorus and a sine for vibrato. We have not seen the
notes. That project estimates how the delay follows the LFO, and the filter. Its stereo is dry on one output and delayed on the
other. Its licence is not a standard one, so use its facts and not its code.

## Solina ensemble

Jürgen Haible's [description](https://github.com/jpcima/ensemble-chorus/blob/master/reference/triple_chorus/triple_chorus.html): three
delay lines, each moved by a slow and a fast LFO together, with the three lines about 120 degrees apart, and a 12 kHz
filter before them. The original makes its LFOs from filtered square waves, so the balance and the angles are slightly
off. He thinks this may be part of its sound.

## CE-3

[EGFxSet](https://zenodo.org/records/7044411) has electric guitar notes played dry and through a real CE-3 pedal. We have not
downloaded it or checked its settings. It would be the first measured pedal, if a CE-3 is wanted.
