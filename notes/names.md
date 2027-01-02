# How the plug-ins are named

A name says what it is, whose instrument it is based on, and that instrument's year: **Drum-L82** is a drum machine, after Linn's, of 1982. A maker's own names stay out of the name and off the panel; the README's table and each manual give the original.

Frankensynth-26 and Tape-70 have no single original, and so no maker's code. The crate, its folder and its pictures have the name in small letters without the dash: `druml82`.

## Makers

A code belongs to one maker for good, and is never given to another. One letter goes to a maker we have, or expect to have, several from; others get two.

| Code | Maker | Names |
|---|---|---|
| A | ARP | String-A74, Ensemble-A74, Duo-A78 |
| Ad | Audio & Design | Comp-Ad72 |
| An | Analog/Digital Associates | Flange-An79 |
| Bo | Boss | Chorus-Bo79, Chorus-Bo85, Echo-Bo81 |
| C | Casio | Digi-C84 |
| Cm | Countryman | Phase-Cm74 |
| Da | Dallas Arbiter | Fuzz-Da66 |
| Du | Dunlop | Wah-Du82 |
| E | EMS | Desk-E71, Grid-E71, Talk-E76, Talk-E77 |
| Eh | Electro-Harmonix | Echo-Eh78, Flange-Eh78, Fuzz-Eh70, Phase-Eh74 |
| Et | EMT | Plate-Et57 |
| Ev | Eventide | Pitch-Ev75 |
| F | Fairlight | Sample-F83 |
| Fa | Fairchild | Comp-Fa59 |
| H | Hammond | Organ-H55 |
| Ib | Ibanez | Drive-Ib79 |
| If | Interfax | Fuzz-If75 |
| K | Korg | Drum-K66, Mono-K78, Drum-K79 |
| L | Linn | Drum-L82 |
| Le | Leslie (Electro Music) | Rotor-Le63 |
| M | Moog | Mono-M70 |
| Ma | Maestro | Filter-Ma74 |
| Mu | Musitronics | Filter-Mu72, Phase-Mu75 |
| Mx | MXR | Phase-Mx74, Phase-Mx75, Phase-Mx76 |
| Ob | Oberheim | Mono-Ob74, Drum-Ob80, Octa-Ob80 |
| Om | ondes Martenot | Wire-Om75 |
| P | PPG | Table-P82 |
| Pc | ProCo | Drive-Pc79 |
| Pu | Pultec (Pulse Techniques) | Eq-Pu61 |
| R | Roland | Echo-R77, Quad-R78, Drum-R78, Chorus-R79, Drum-R80, Bass-R81, Drum-R81, Octa-R81, Mono-R82, Poly-R82, Chorus-R82, Drum-R83, Hybrid-R87 |
| S | Sequential Circuits | Poly-S78 |
| Se | Shin-ei | Phase-Se68, Fuzz-Se73 |
| Sy | Systech | Filter-Sy75 |
| Te | Teletronix | Comp-Te62 |
| Ty | Tycobrahe | Fuzz-Ty75 |
| Ur | UREI | Comp-Ur70 |
| Vo | Vox | Organ-Vo66 |
| Y | Yamaha | Twin-Y77, Digi-Y83 |

Kept for makers that may come: Ak Akai, Bu Buchla, Em E-mu, En Ensoniq, Fa Farfisa, Ho Hohner, Kw Kawai, Kz Kurzweil, Lx Lexicon, Me Mellotron, N New England Digital, Rh Rhodes, Si Simmons, W Wurlitzer, Wd Waldorf.

## What a new name must not change

A project finds a plug-in by its four-letter Audio Unit code (`SUBTYPE` in `bundle.env`) and its CLAP ID, never by its name. Both stay as they were first given, so most still say the name without the maker: Mono-R82's CLAP ID ends in `mono82`. The app keeps each synth's settings under that end of the CLAP ID.

## The names before

Until 29 December 2026 the names had no maker: Mono-R82 was Mono-82, and Wire-Om75 was Wire-75. Take the letters out of any name in the table to get its old one, except for two: Drum-L82 was half of Drum-82, and Drum-Ob80 has had no other name.

What still takes an old name: `scripts/synth --to Mono-82`, and the app's `--synth mono82`. `scripts/bundle.sh` finds an installed plug-in under its old name too, to replace or uninstall it.
