# Drum-R78: how it is made

A drum machine based on the Roland CR-78 of 1978. All fourteen voices, the noise, the accent and the amplifier are solved from their circuits; the rhythms are our own, in the styles that the original's buttons name.
Every voice agrees with its drawing in ngspice, to within 0.9 dB in loudness, and the noise voices are near one real unit's recordings. Some of Roland's own test figures aren't met, [because the drawing doesn't make them](#against-rolands-test-figures).
How to use it is in the [manual](../plugins/drumr78/README.md).
Diagram: [drum-r78-flow.html](drum-r78-flow.html); select a box for what the original does there and what ours does.

## Sources

| Source | Gives |
|---|---|
| Roland, [CR-78 Service Notes](https://archive.org/details/Roland_CR-78_service_notes_alt), 20 June 1979: "the notes" | the voices' and the logic's circuits, and on page 15 each voice's pitch, length and level. Read twice, independently, and settled against the print (F-1440 to F-1447, F-1280) |
| Roland, [CR-78 Owner's Manual](https://archive.org/details/synthmanual-roland-cr-78-owners-manual) | what each button and switch does |
| wikter, [CR-78 single hits](https://freesound.org/people/wikter/packs/40417/), CC0: "the recordings" | ten sounds of one unit, as the site's compressed previews. No sample of them is here |
| Roland, [CR-68 Service Notes](https://www.polynominal.com/roland-cr68/Roland%20CR-68%20ServiceManual.pdf), 15 March 1979 | the same voices, fewer of them: settles one capacitor, and which coils exist. Its last page prints rhythms, which weren't read |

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

**Where the drawing doesn't settle it:**

| Question | The sources | Ours | Why |
|---|---|---|---|
| How much do the coils lose? | no page says | 140 ohm in the two of 700 mH, 170 ohm in the five of 45 mH | [fitted to three recordings](#the-coils-losses) |
| How many mH has the tambourine's coil, L5? | no value anywhere. Page 16 lists it as a part of its own, no. 31 "1R", beside no. 30 of 45 mH and no. 33 of 700 | 45, for want of a value | probably wrong, and with it the tambourine's 4.1 kHz. At 700 mH it would be 1.0 kHz (F-1280) |
| C526, in the maracas | .27 uF, clearly printed | .027 uF | the CR-68 and eleven like parts here have that, and a recording falls as it makes it (F-1442) |
| Transistors' gain | classes, on page 16: 2SC900-F, 2SC1815-GR, 2SA1015-Y | 400, 300 and 180 | the middle of GR (200 to 400) and of Y (120 to 240). For 2SC900 only a least of 250 was found, not what F is (F-1281) |
| How loud does the noise's transistor hiss? | "selected" | so that each of its four trimmers reaches its level on page 15 | the trimmers were set by those levels in the factory (F-1274) |
| Which jack is LOW? | pages 3 and 13 disagree | page 3: LOW behind 10 k, HIGH behind 220 k with a small capacitor across it | its loads fit (F-1441) |

**Left out:** the transistors that keep quiet as the power comes and goes (Q532, Q535), and the thump that they don't catch.

## The guiro

Its tone and its scrape share the resistor and the capacitor at their emitters. What flows through the scrape's second transistor lifts them from the 1.14 V that the resistors alone give to 2.13 V, so the tone opens much less than it seems to on the drawing. With the emitters held at 1.14 V it was 7 to 18 dB too loud (F-1275).
The fast scrape opens its transistor so little that 9 mV at the base make 3 dB. So what it starts from has to be right: 2.223 V behind the 2.2 M to its base and 2.134 V at the foot, both taken from the scrape's own circuit at rest. With 0 V behind the 2.2 M the first scrape lost its start, by 48 dB in the first hundredth of a second and 6 in the next (F-1283). Page 15 gives two rates, 125 and 77 Hz, and one trimmer sets both, so no setting meets them exactly.

## The rhythms

Ours are our own, written in the styles that the buttons name, in [`rhythms.txt`](../plugins/drumr78/src/rhythms.txt). The original's are in its memory chips, and Roland printed patterns in two places: in the CR-78's owner's manual, and on the last page of the CR-68's service notes, for the same styles.
Whoever wrote ours read neither the chips nor those pages. Nor has anybody compared ours with them since, so how alike they are isn't known (F-1282).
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

One stroke of each, from netlists typed by others, with a tone in place of the noise, over 150 ms and with every sample:

| | What differs, in dB below the sound | Louder by |
|---|---|---|
| Bass drum | 26.0 | -0.12 dB |
| Bass drum, accented | 23.1 | -0.54 dB |
| High bongo | 13.4 | +0.29 dB |
| Low bongo | 17.1 | +0.02 dB |
| Low conga | 13.4 | -0.21 dB |
| Claves | 12.8 | +0.01 dB |
| Rim shot | 14.2 | -0.05 dB |
| Rim shot, accented | 16.6 | -0.44 dB |
| Snare | 21.0 | +0.55 dB |
| Hi-hat | 16.1 | +0.18 dB |
| Cymbal | 13.7 | +0.31 dB |
| Maracas | 13.6 | +0.18 dB |
| Tambourine | 26.1 | -0.14 dB |
| Tambourine, soft | 26.8 | -0.28 dB |
| Guiro | 20.5 | -0.54 dB |
| Guiro, fast | 17.2 | -0.64 dB |
| Metallic beat | 18.9 | -0.88 dB |
| Cow bell | 36.5 | -0.08 dB |

Most of what differs in the voices that ring is pitch, by half a percent or less. Accented, the bass drum is 0.55 dB softer than in ngspice.
ngspice itself needs steps of 1 us and the trapezoidal rule here: with its gear rule and steps of 5 us the guiro came out 14 dB off and the claves 15 (F-1276).

### Against Roland's test figures

Page 15 gives each voice's pitch, its level at pin 34 from peak to peak, and how long it takes to fall to a tenth. Ours first, then page 15's:

| | Level, V | Fall, ms | Pitch, Hz |
|---|---|---|---|
| Bass drum | 0.41 / 0.4 | 106 / 100 | 63 / 62.5 |
| High bongo | 0.16 / 0.15 | 43 / 40 | 603 / 600 |
| Low bongo | 0.22 / 0.15 | 40 / 40 | 404 / 400 |
| Low conga | 0.35 / 0.3 | 145 / 150 | 210 / 208 |
| Claves | 0.16 / 0.15 | 22 / 18 | 2371 / 2630 |
| Rim shot | 1.47 / 0.8 | 3 / 5 | 1442 / 1480 |
| Snare | 0.86 / 0.7 | 56 / 60 | — |
| Hi-hat | 0.43 / 0.4 | 52 / 60 | — |
| Cymbal | 0.40 / 0.4 | 264 / 350 | — |
| Maracas | 0.37 / 0.4 | 20 / 20 | — |
| Tambourine | 0.25 / 0.25 | 212 / 220 | — |
| Guiro | 0.36 / 0.3 | — | — |
| Metallic beat | 0.36 / 0.35 | 56 / 50 | — |
| Cow bell | 0.09 / 0.2 | 60 / 60 | — |

**Not met, and no value was changed to meet them:** the claves are 10 % low, the rim shot is too loud and too short, and the cow bell has half its level. ngspice says the same of the drawing (F-1284). The low bongo is louder, and the cymbal shorter. The maracas take 20 ms here and 26 in ngspice, where the time is taken in finer steps.
Page 15 contradicts itself on the claves: it prints 2630 Hz beside a wave of 0.43 ms, which is 2326 Hz.
The trimmers of the bass drum, bongos, conga and cow bell are set for page 15's pitches, those of the noise for its levels, and the second one of each skin for its length. None of the figures that are missed has a trimmer of its own.
**BALANCE stood in the middle for this table.** Page 15 has it lowest for the bass drum, which then has 0.49 V here, and highest for hi-hat and cymbal, which then have 13 % more than in the table.

### The coils' losses

| Coils | Fitted to | Gives | Tried on | Result |
|---|---|---|---|---|
| 700 mH: claves, rim shot | how long the claves ring: 9.5 ms for a factor e | 140 ohm | the rim shot | falls in 1.8 ms, the recording in 2.5: holds less well |
| 45 mH: hats, tambourine, guiro, cow bell, metallic beat | the spectrum of hi-hat and cymbal from 2 to 14 kHz | 144 ohm if LOW was recorded, 192 if HIGH; off by 3.3 and 2.7 dB | the maracas' spectrum | off by 2.8 and 2.2 dB: holds |

Used: 140 and 170 ohm. It is one unit, and its previews are compressed (F-1272).

### Against the recordings

Ten hits of one unit, one stroke of each, from compressed previews. So levels aren't known, nothing is said above 14 kHz, and one stroke can't tell how much they vary (F-1465). `fxmatch hit` needs three of each and can't judge these.

| | Strongest pitch, recording / ours | Until 99 % of its energy has passed, ms | Largest difference in an octave within 30 dB of the whole |
|---|---|---|---|
| Bass drum | 62 / 58 Hz | 68 / 88 | +3.9 dB |
| Claves | 2558 / 2370 Hz | 21 / 22 | -9.6 dB |
| Cymbal | 8801 / 8909 Hz | 278 / 252 | -1.3 dB |
| High bongo | 602 / 605 Hz | 21 / 32 | -3.6 dB |
| Hi-hat | 8512 / 8941 Hz | 48 / 44 | -0.8 dB |
| Low bongo | 408 / 405 Hz | 21 / 33 | -3.6 dB |
| Low conga | 208 / 210 Hz | 77 / 134 | -3.8 dB |
| Maracas | 8544 / 8652 Hz | 28 / 18 | -1.1 dB |
| Rim shot | 1561 / 1442 Hz | 2 / 2 | +3.9 dB |
| Snare | —, noise | 54 / 50 | +10.9 dB |

**That unit's snare has much more noise for its body** than ours, which has the 0.4 V that page 15 wants after 20 ms. Its trimmer seems to stand higher: with ours at 33 % of its way and not 20 the difference shrinks from 11 to 7 dB. Page 15 was kept.
The claves and the rim shot are higher there than the drawing gives. The bongos and the conga fall faster in it: their trimmers may stand elsewhere. No recording of tambourine, guiro, cow bell or metallic beat was compared.

### Accent, fades, triggers

- **Accent:** 0, 7.7 and 13.3 dB with ACCENT at 0, half and full.
- **Keys while the rhythm fades:** they play at full loudness, through a second amplifier that the fades don't move, and neither cuts the other off. The original has one amplifier and no keys.
- **A key's trigger** lasts 5 ms at any tempo, so a second stroke 12 ms after the first is heard. The guiro's keys last 11 and 5 clocks.
- **All notes off** ends what sounds within 20 ms, and the rhythm runs on. A stroke in the same sample or up to 3 ms later is whole, and what sounded still fades.
- **A stroke softer than the original's** has a copy of the circuit for itself, turned down behind it; each circuit is there four times. Beside one that rings, its own voice or one that shares the circuit, 10 to 300 ms before, at velocities of 3 to 64, each is as loud as by itself within 0.1 dB, and what rings within 0.5 (F-2045).
  Plain and accented strokes share one copy, as on the original. With all four ringing, the weakest gives way, but never a stroke that has just begun (F-2046).
- **Hi-hat, cymbal and maracas follow the velocity** like all other voices: a hi-hat at 25 is 13 dB softer than when they opened their transistor less far.
- **Fades:** with FADE OUT off the sound is gone 0.1 s after STOP, with SHORT after 3.6 s and with LONG after 8.7 s.
- **The guiro** scrapes for 0.48 s at 120 beats a minute in the test's rhythm and 0.94 s at 60. Every other voice changes by less than 0.1 dB from 40 to 300.

### What could throw it off

A stroke from true rest is as one on a voice whose circuits have long been running, within 0.3 dB in the first two hundredths of a second. Strokes of any strength after any other, knobs that jump, noise from a microvolt to 30 V, hosts from 1.2 to 768 kHz with every patch. Every sample had an answer. Where the guiro's two transistors switch at once, a sample can need sixteen finer steps. After a reset or the end of the last sound it is silent and rests.

### Steps and folding

At 48 kHz the circuits are solved at 96, with FINE at 192. Against steps eight times as fine, what differs up to 20 kHz:

| | dB below the sound | with FINE |
|---|---|---|
| Bass drum | 56 | 64 |
| Conga | 44 | 52 |
| Low bongo | 40 | 48 |
| High bongo | 37 | 44 |
| Guiro | 35 | 50 |
| Metallic beat | 34 | 46 |
| Cow bell | 34 | 46 |
| Tambourine | 34 | 46 |
| Snare | 31 | 44 |
| Maracas | 29 | 42 |
| Hi-hat | 28 | 40 |
| Rim shot | 28 | 35 |
| Cymbal | 26 | 35 |
| Claves | 23 | 31 |

### What it costs

In % of a core at 48 kHz: the least of three runs of the plug-in with `scripts/cost.py`, loading taken off, with millions of instructions a second behind it.

| Nothing sounding | The rhythm it opens with | Carnival Float, the dearest patch | Every voice eight times a second |
|---|---|---|---|
| 0.9 (116) | 5.1 (634) | 11.5 (1,350) | 23.7 (2,768) |

The instructions repeat to half a percent. The share of a core hangs on what else the Mac does: another run of these gave 0.8, 6.0, 12.7 and 25.5 %. FINE takes up to twice as much.
Played by hand, where hardly two strokes are as loud, a beat on four voices takes 6 %, and every voice on every sixteenth at 120, which keeps all four copies of each circuit ringing, 25 to 45; with FINE 10, and 53 to 86 (F-2046).

**In a browser** (`web/test.mjs` in Chromium) it opens, a key is heard, and START/STOP starts and stops the rhythm.

**Not done:** nobody has listened to it. It hasn't been opened in Logic.
