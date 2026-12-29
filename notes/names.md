# How the plug-ins are named

A name says what it is, whose instrument it is based on, and that instrument's year: **Drum-L82** is a drum machine, after Linn's, of 1982. A maker's own names stay out of the name and off the panel; the README's table and each manual give the original.

Drum-Ob80 and Drum-L82 have such names. The others still have a kind and a year without the maker, and get theirs in one change: Drum-80 becomes Drum-R80. Frankensynth-26 and Tape-70, which have no single original, keep their names.

## Makers

A code belongs to one maker for good, and is never given to another. One letter goes to a maker we have, or expect to have, several from; others get two.

| Code | Maker | Names |
|---|---|---|
| A | ARP | String-A74, Ensemble-A74, Duo-A78 |
| C | Casio | none yet |
| Cm | Countryman | Phase-Cm74 |
| E | EMS | Desk-E71, Grid-E71, Talk-E77 |
| F | Fairlight | Sample-F83 |
| K | Korg | Mono-K78, Drum-K79 |
| L | Linn | Drum-L82 |
| M | Moog | Mono-M70 |
| Ob | Oberheim | Drum-Ob80, Octa-Ob80 |
| Om | ondes Martenot | Wire-Om75 |
| P | PPG | Table-P82 |
| R | Roland | Quad-R78, Drum-R80, Bass-R81, Mono-R82, Poly-R82, Chorus-R82, Hybrid-R87 |
| S | Sequential Circuits | Poly-S78 |
| Y | Yamaha | Twin-Y77, Digi-Y83 |

Kept for makers that may come: Ak Akai, Bu Buchla, Eh Electro-Harmonix, Em E-mu, En Ensoniq, Ev Eventide, Fa Farfisa, H Hammond, Ho Hohner, Kw Kawai, Kz Kurzweil, Lx Lexicon, Me Mellotron, Mx MXR, N New England Digital, Rh Rhodes, Si Simmons, Vx Vox, W Wurlitzer, Wd Waldorf.

## What a new name must not change

A project finds a plug-in by its four-letter Audio Unit code (`SUBTYPE` in `bundle.env`) and its CLAP ID, never by its name. Both stay as they were first given: Drum-L82's CLAP ID still says `drum82`.
