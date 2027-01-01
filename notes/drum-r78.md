# Drum-R78: how it is made

A drum machine based on the Roland CR-78 of 1978. All fourteen voices, the noise, the accent and the amplifier are solved from their circuits; the rhythms are our own, in the styles that the original's buttons name.
Diagram: [drum-r78-flow.html](drum-r78-flow.html); select a box for what the original does there and what ours does.

## Sources

| Source | Gives |
|---|---|
| Roland, [CR-78 Service Notes](https://archive.org/details/Roland_CR-78_service_notes_alt), 20 June 1979: "the notes" | the voices' and the logic's circuits, and on page 15 each voice's pitch, length and level. Read twice, independently, and settled against the print (F-1440 to F-1448) |
| Roland, [CR-78 Owner's Manual](https://archive.org/details/synthmanual-roland-cr-78-owners-manual) | what each button and switch does |
| wikter, [CR-78 single hits](https://freesound.org/people/wikter/packs/40417/), CC0: "the recordings" | ten sounds of one unit, as the site's compressed previews. No sample of them is here |
| Roland, [CR-68 Service Notes](https://www.polynominal.com/roland-cr68/Roland%20CR-68%20ServiceManual.pdf), 15 March 1979 | the same voices, fewer of them: settles one capacitor |

## The voices

A voice is split where the original has a point that hardly feels what comes after it. All meet at one wire, the bus, in front of the amplifier; each voice is solved with the amplifier's input resistance in place of the rest, and gives a current.

| Part | Voices | What is solved |
|---|---|---|
| Skin | bass drum, both bongos, conga, the snare's body | one transistor that almost oscillates, struck through a diode |
| Coil | claves, rim shot | a coil and capacitors that ring, struck through a diode |
| Gate | hi-hat, cymbal, maracas, snare's noise, tambourine, cow bell, metallic beat | a pulse shuts a transistor for a moment, which lets a capacitor charge; then it runs down |
| Tone | the same, and the guiro | a transistor that the capacitor opens for noise or tones, with a coil or a resistor as its load |
| Scrape | guiro | two transistors that switch each other, in place of a gate |
| Bells | cow bell | two transistors that oscillate all the time |
| Amplifier | all | the two stages; the amplifier between them, whose current is the accent and the fade, is a formula |

**Triggers last as long as the clock's pulse,** so their length follows the tempo. Only the guiro hears it: every other voice is struck by the trigger's first edge, and from 40 to 300 beats a minute changes by less than 0.1 dB.

## What is checked

Each voice against ngspice from a netlist typed on its own, and against page 15; coil losses are fitted to some of the recordings and tried on the others; steps, folding, loud noise, a microvolt and silence as in the other drum machines.
