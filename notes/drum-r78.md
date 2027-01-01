# Drum-R78: how it is made

A drum machine based on the Roland CR-78 of 1978. All fourteen voices, the noise, the accent and the amplifier are solved from their circuits; the rhythms are our own, in the styles that the original's buttons name.
How to use it is in the [manual](../plugins/drumr78/README.md).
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

**Which voices stand where the drawing stops being enough:**

| Question | The sources | Ours | Why |
|---|---|---|---|
| How much do the coils lose? | no page says | 140 ohm in the two of 700 mH, 170 ohm in the five of 45 mH | [fitted to three recordings](#the-coils-losses) |
| How many mH has the tambourine's coil, L5? | no value anywhere | 45, as its neighbours | a guess, and with it the tambourine's 4.1 kHz (F-1443) |
| C526, in the maracas | .27 uF, clearly printed | .027 uF | the CR-68 and eleven like parts here have that, and a recording falls as it makes it (F-1442) |
| Transistors' gain | types only | 400 for those that amplify, 300 for those that switch, 180 for the PNP | the middle of their types' ranges |
| How loud does the noise's transistor hiss? | "selected" | so that each of its four trimmers reaches its level on page 15 | the trimmers were set by those levels in the factory (F-1274) |
| Which jack is LOW? | pages 3 and 13 disagree | page 3: LOW behind 10 k, HIGH behind 220 k with a small capacitor across it | its loads fit (F-1441) |

**Left out:** the transistors that keep quiet as the power comes and goes (Q532, Q535), and the thump that they don't catch.

## The guiro

Its tone and its scrape share the resistor and the capacitor at their emitters. What flows through the scrape's second transistor lifts them from the 1.14 V that the resistors alone give to about 2.15 V, so the tone opens much less than it seems to on the drawing. With the emitters held at 1.14 V it was 7 to 18 dB too loud (F-1275).
The fast scrape opens its transistor so little that 9 mV at the base make 3 dB, which is as far off ngspice as ours is. Page 15 gives two rates, 125 and 77 Hz, and one trimmer sets both, so no setting meets them exactly.

## The rhythms

The original's are in its memory chips. We have not read those, nor the page of the owner's manual that prints the rhythms as notes, so that none of ours can be a copy. Ours are written in the styles that the buttons name, in [`rhythms.txt`](../plugins/drumr78/src/rhythms.txt).
How rhythms, variations, programs and added voices work together follows the owner's manual.

| | The original | Ours |
|---|---|---|
| Two rhythms at once | two buttons pushed together | the button, and PUSHED TOGETHER WITH |
| A program | tapped in on a pad or the WS-1 writer, step by step | drawn in a drawer: the same two measures of four instruments |
| The metallic beat | on every stroke of hi-hat and cymbal, or the tambourine's pulses while those are cancelled | the same |
| How long a trigger is | the high part of the clock; the share isn't printed | 0.6 of a clock, between the 0.58 and 0.67 that the drawings show |

## Where the code is

| Part | File |
|---|---|
| Voices, bus, amplifier | [`kit.rs`](../plugins/drumr78/src/kit.rs) and the files in `kit/`, one for each row of the first table |
| Rhythms, variations, programs, clock | [`beat.rs`](../plugins/drumr78/src/beat.rs) |
| Keys, triggers, fades, jacks | [`voice.rs`](../plugins/drumr78/src/voice.rs) |
| Panel | [`boxed.rs`](../crates/synth-panel/src/boxed.rs) and its drawing |

`Drawn` and `Paced` in `kit/drawn.rs` are Drum-R83's with small changes, copied until the drum machines share a crate.

## What was checked

By the tests in `plugins/drumr78/src`, the checks in `plugins/drumr78/checks.sh`, [`drumr78_circuits.py`](../scripts/drumr78_circuits.py) and [`drumr78_recordings.py`](../scripts/drumr78_recordings.py).

### Against ngspice

One stroke of each, from netlists typed by others, with a tone in place of the noise, over 120 ms:

@NG@

Most of what differs in the voices that ring is pitch, by half a percent or less. Accented, the bass drum is 0.55 dB softer than in ngspice.
ngspice itself needs steps of 1 us and the trapezoidal rule here: with its gear rule and steps of 5 us the guiro came out 14 dB off and the claves 15 (F-1276).

### Against Roland's test figures

Page 15 gives each voice's pitch, its level at pin 34 from peak to peak, and how long it takes to fall to a tenth. Ours, measured the same way:

@SHEET@

**Not met, and nothing was changed to hide it:** the claves are 10 % low, the rim shot is too loud and too short, the conga is too short, and the cow bell has half its level. ngspice says the same of the drawing (F-1448). The low bongo is louder, and the cymbal shorter. The maracas take 20 ms here and 26 in ngspice, where the time is taken in finer steps.
The trimmers of the bass drum, bongos, conga and cow bell are set for page 15's pitches, and those of the noise for its levels.

### The coils' losses

@COILS@

### Against the recordings

Ten hits of one unit, one stroke of each, from compressed previews. So levels aren't known, nothing is said above 14 kHz, and one stroke can't tell how much they vary (F-1465). `fxmatch hit` needs three of each and can't judge these.

@REC@

The claves, the rim shot and the snare are where that unit and the drawing differ most. The bongos and the conga fall faster in it: their trimmers may stand elsewhere. No recording of tambourine, guiro, cow bell or metallic beat was compared.

### Accent, fades, triggers

- **Accent:** 0, 7.7 and 13.3 dB with ACCENT at 0, half and full.
- **Fades:** @FADES@
- **The guiro** scrapes for 0.48 s at 120 beats a minute in the test's rhythm and 0.94 s at 60. Every other voice changes by less than 0.1 dB from 40 to 300.

### What could throw it off

Strokes of any strength after any other, knobs that jump, noise from a microvolt to 30 V, hosts from 1.2 to 768 kHz with every patch. Every sample had an answer. Where the guiro's two transistors switch at once, a sample can need sixteen finer steps. After a reset or the end of the last sound it is silent and rests.

### Steps and folding

At 48 kHz the circuits are solved at 96, with FINE at 192. Against steps eight times as fine, what differs up to 20 kHz:

@STEPS@

### What it costs

@COST@

**Not done:** nobody has listened to it. It hasn't been opened in Logic.
