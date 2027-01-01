# How to make music with circuits: the plan for the tutorial

Status, 1 Jan 2027: lessons 1 to 13 (steps 1 to 3) are built in `learn/guide` (`node learn/build.mjs guide/sound`, `guide/volts` and `guide/silicon`). Lessons 1 to 8, 10 and 11 are the first version. Next is step 4, lessons 14 to 16.

A guide in 25 short lessons, from what a note is to a whole schematic read without help. As a page to click through:
[tutorial-flow.html](tutorial-flow.html) (download it and open it in a browser).

**Reader.** Somebody who plays or loves synths and knows no electronics. School arithmetic is enough.

**Test of success.** We show a drawing from [an article](how-it-works.md) with its names and notes taken off. The reader names each block's job, says what a changed part will do, then changes it and sees. It works
when two or three people who couldn't do this before can do it for one drawing each from the TB-303, the TR-808 and the MS-20. The path covers all 30 drawings of the three articles.

## The path

Worked back from the articles' drawings: each kind of part and each of 87 ideas in them has a lesson. "Opens" means that after this lesson nothing in the drawing is new, or in brackets that a piece of it can be read.

**Sound**

| | Lesson | Builds on | Drawings it opens |
|---|---|---|---|
| 1 | **A note is a number.** A note is so many vibrations a second. Twice as many is the same note an octave up. | – | – |
| 2 | **Same note, different sound.** A steady tone is a stack of notes, its harmonics, at 2, 3, 4… times its frequency. How strong each is makes it bright, hollow or soft. | 1 | the two waves that it can make (in TB-303, oscillator) |
| 3 | **A synth in four boxes.** One box makes a tone, one takes harmonics away, one sets the loudness. A fourth, the envelope, moves the others over time. | 2 | – |

**Volts**

| | Lesson | Builds on | Drawings it opens |
|---|---|---|---|
| 4 | **Volts push, resistors hold back.** Voltage pushes current through a resistance. Two resistors in a row share the voltage, and that is what a knob is. | 1 | the resistors that turn six bits into a note’s voltage (in TB-303, pitch and slide) |
| 5 | **A capacitor takes time.** A capacitor fills through a resistor, fast at first and ever slower. After R × C seconds it is 63 % there. | 4 | C35, which makes the slide (in TB-303, pitch and slide) |
| 6 | **A capacitor that starts over.** Fill a capacitor to an upper mark, empty it to a lower one, and fill it again. It never stops, and that is an oscillator. | 5 | the six oscillators (in TR-808, six oscillators) |
| 7 | **The op-amp compares, copies and adds.** It compares two voltages and swings to one supply or the other. Lead its output back to its − input and it keeps the two equal instead: a copier, an amplifier, a mixer. | 6 | TR-808: mixer |
| 8 | **One resistor, one capacitor, less treble.** A resistor feeding a capacitor lets slow changes through and swallows fast ones. Each such stage takes off 6 dB for every octave above the cutoff. | 2, 7 | the filter behind the noise (in TR-808, noise) |

**Silicon**

| | Lesson | Builds on | Drawings it opens |
|---|---|---|---|
| 9 | **The diode: one way only.** A diode conducts one way, and only once about 0.6 V push it. | 7, 3 | the two diodes that fold the saw (in MS-20, first oscillator) |
| 10 | **The transistor as a switch.** A small current into its base lets a large one through. Off, half on, on: first the two ends. | 9 | TB-303: pitch and slide |
| 11 | **The transistor in between.** Rest it half on, and a small wiggle at the base is a large one at the collector. Finding that rest is called bias, and many of a schematic’s resistors are there for it. | 10 | TR-808: trigger and accent |
| 12 | **Straight lines, and shapes cut from them.** Fill the capacitor with a steady current and its curve becomes a straight line: a saw. The other waves are cut from it. | 6, 11, 2 | MS-20: first oscillator |
| 13 | **18 millivolts to the octave.** A transistor’s current doubles for each 18 mV at its base. That turns equal steps of voltage into equal steps on the keyboard. Heat spoils it twice, and two tricks mend it. | 12, 7 | TB-303: oscillator; MS-20: keys and pitch |

**Colour**

| | Lesson | Builds on | Drawings it opens |
|---|---|---|---|
| 14 | **Feed it back and it rings.** Return some of a filter’s output at the right moment and it favours one frequency. Return more and it rings when struck. Return enough and it whistles for ever. | 8, 9 | TR-808: six oscillators |
| 15 | **The ladder: a filter that a voltage moves.** A junction resists less the more current runs through it. Use junctions for the filter’s resistors, and one current moves the whole filter. | 14, 13 | TB-303: diode ladder |
| 16 | **Two other ways: the KORG35 and the OTA.** A transistor can itself be the resistor, or a chip can fill the capacitor at a speed that a current sets. | 15 | MS-20: early low-pass, early high-pass, later low-pass, later high-pass |

**Motion**

| | Lesson | Builds on | Drawings it opens |
|---|---|---|---|
| 17 | **Envelopes: a note’s shape in time.** A gate fills a capacitor and a knob decides how fast it empties. That voltage opens the filter and the amplifier. | 3, 13 | TB-303: envelope, accent, cutoff |
| 18 | **Loudness from a voltage.** To shape a sound, something must multiply it by the envelope. Three ways: an OTA, one transistor as a resistor, one transistor that chops. | 17, 16 | TB-303: amplifier; MS-20: amplifier |
| 19 | **Slow waves and held values.** An oscillator too slow to hear can move a knob for you. A switch and a capacitor can freeze any voltage. | 12, 3 | MS-20: modulation generator, sample and hold |
| 20 | **A sound that steers.** Turn a sound into three signals: how loud it is, when it starts, how high it is. For the last, make one equal pulse for each wave and average them. | 14, 11 | MS-20: loudness and trigger, pitch converter |
| 21 | **Two sounds into one.** Multiply two tones and you hear their sum and their difference, and neither of the two. Four logic gates do it to square waves. | 12 | MS-20: ring and mixer |

**Machines**

| | Lesson | Builds on | Drawings it opens |
|---|---|---|---|
| 22 | **Struck, not played.** A drum needs no oscillator. Hit a resonator and shape how it dies. | 14, 18 | TR-808: bass drum, rim shot and claves |
| 23 | **One hiss, four drums.** Push a junction the wrong way until it breaks down, and it hisses. Filter that and shape it, and it is a snare, a clap or a shaker. | 22, 20 | TR-808: toms and congas, noise, snare drum, hand clap, maracas |
| 24 | **Six squares make metal.** Six square waves that fit no scale clash. Keep only the top of the clash, chop it to an envelope, and it is a cymbal. | 22, 20 | TR-808: cow bell, cymbal, hi-hats |
| 25 | **Read one alone.** A drawing is read by its blocks. Find the sound’s way, find what moves it, name each block, then predict. | 23, 24, 19, 21 | any of them, unlabelled |

**Afterwards: many notes at once** (a closing page, not a lesson). One voice is a board full of parts. How do you get twelve? Organs divided a few oscillators down, string machines thickened one voice with delays, chips shrank the board, and numbers replaced it.

Hard sync is a short extra in lesson 21, because none of the three has it. The page has each lesson's diagram, what the reader changes, hears and sees, its challenge and its sources.

What the articles after these will bring:

| Article | Ideas, and the lesson with room for each |
|---|---|
| Solina | dividers (afterwards), an envelope for every key (17), three bucket brigades and two slow sweeps (afterwards) |
| KR-55 | bridged Ts, struck (22), a transistor as a resistor (16), square waves paired by exclusive-or (21), choppers, stacked (18), a coil (14) |
| Synthi | the diode ladder (15), three oscillators (12), a ring modulator from transistors (21), noise from a junction (23), the envelope shaper (17), pins that are resistors (7), a spring as a delay (afterwards) |

## A lesson

- One to four figures and at most 340 words outside the fold, which `learn/checks/guide.mjs` counts. The sum behind it is folded away, and no lesson depends on one.
- The figure is a drawing that is its own netlist, as in the articles. The reader turns something, hears it, and sees it on the oscilloscope and the spectrum.
- A challenge only where it teaches. It measures the circuit, so any right answer counts, once it has been left alone for a moment.
- Do first, name after. No word that hasn't been explained. From lesson 4 on it ends at a real drawing or a piece of one, linked.

Lesson 6 is written out in full on the page.

## Innovations

Each is told in its lesson, beside the circuit that shows it: what couldn't be done before, who solved it, how. The lesson says only what a source that we opened says.

| Lesson | Innovation | Who, and what the source is worth |
|---|---|---|
| 13 | Control by voltage | Moog, AES preprint 346, October 1964: read. Its oscillator follows the voltage in a straight line, and a playing strip whose resistance doubles every 6½ inches makes the octaves equal. The version of July 1965 is said to have an exponential oscillator: not read, so not mentioned |
| 13 | A matched pair against heat | nobody credited yet; how it works is settled |
| 14 | Filters without coils | Sallen and Key, 1955: second-hand |
| 14 | Drums from a bridged T | in Korg's Mini Pops 120 as early as 1976, before Roland's: Werner, Abel and Smith, read |
| 15 | The transistor ladder | Moog, US 3,475,623, filed 1966: read |
| 15 | The diode ladder | Cockerell, EMS VCS3, 1969. Because diodes were cheaper (Gardner, citing interviews with Cockerell) or to get round Moog's patent (Stinchcombe, no source given): both read, both can be true, and we show both |
| 16 | The KORG35 | Korg, for its PS synthesizers, then the MS-20: read, in our article |
| 16 | The OTA on a chip | RCA's CA3080, 1969: second-hand |
| 17 | Accents that climb | the TB-303, Kikumoto; explained by Whittle: read, in our article |
| 18 | The chopper | Roland's "swing type VCA", TR-808: read, in our article; who had it first is open |
| 21 | Ring modulation | Cowan, after Keith, both Bell Labs, 1934: second-hand |
| 21 | Hard sync | no source found for who came first: nobody credited |
| after | Bucket-brigade delay | Sangster and Teer, Philips, 1969: second-hand |
| after | Voice chips | Rossum's SSM2040, then Curtis's chips, in the Prophet-5: second-hand |
| after | The oscillator that counts | Roland's Junos; sources disagree on which model brought which scheme: open |
| after | FM | Chowning, found 1967, US 4,018,121; the licence to Yamaha is dated 1973 or 1974: read |

A second-hand or open one is read in the original before its lesson is written. Links are on the page.

## The bench

The articles' engine has the drawings, the solver, changed values and the grey curve "as built". New, all small:

| New | Why |
|---|---|
| Live sound | the solver runs on the browser's sound thread, so a slider is heard as it moves; where that isn't allowed, in the page |
| Exact flips | a switch flips between two steps (F-870). Without it lesson 6's oscillator is 34 cents flat at middle C |
| Oscilloscope with a trigger and a time base | the articles' scope shows calculated stretches |
| Spectrum over a keyboard | harmonics as notes |
| Moving charge | dots move as far as the calculated charge; off for readers who ask for less motion |
| Two circuits switched in step | equally loud, blind if the reader likes |
| Challenges that check themselves | |

All but the switched pair are built: `live.js` (sound and exact flips), `instruments.js` (oscilloscope, spectrum) and `guide.js` (the rest) in `learn/engine`.

**Speed.** One small circuit can be solved live, a whole block of an article can't (F-871). Lessons 15 and 16, which compare whole filters, calculate first. The rule: live if it keeps up at a rate where four times finer steps change nothing audible, otherwise calculate, then play. Phones are not measured.

**Always:** no sound before Play, everything from the keyboard and on a phone, light and dark, no colour as the only sign.

## What keeps it true

- Every figure's circuit goes through ngspice too, with the articles' check. Numbers are calculated by a `claims.mjs`, never typed.
- A script reads the articles' drawings and our list of the ideas in them. It fails if a drawing comes before a part or idea that it needs, if nothing in a lesson shows an idea, or if a lesson leads nowhere. It passes for this path. The list is ours and can miss something. It is `learn/checks/path.mjs`.
- A simplified circuit is called simplified, and links to the real one.
- Two second readers for each part: one checks electronics and history against the sources, one knows no electronics and says where they got lost.
- Our own drawings and words. No scans, nothing copied from a manual or textbook.

## Where it lives

`learn/guide`, beside the articles, with the same engine, build and checks: one folder and one page for each part, a fixed address for each lesson. An article's block can then say "New to this? See lesson 15". On the website only with a release.

## Order of building

It can stop after any step and be whole. Sizes are relative: M is an article like the TR-808's.

| Step | Lessons | What you get | Size | What could go wrong |
|---|---|---|---|---|
| 1. First slice | 1, 2, 4, 5, 6 | The bench, with live sound, a real scope and a spectrum; five lessons, from a note to the TR-808’s six oscillators | M | The form may not work for somebody who knows no electronics. That is what it tests. It doesn’t test transistors or filters |
| 2. Volts, complete | 3, 7, 8 | Three lessons; the first filter | S | Five wirings of an op-amp may be too many for one lesson |
| 3. Silicon | 9, 10, 11, 12, 13 | Five lessons; the first whole drawings of the TB-303 and MS-20 | M | The steepest part. Lessons 10 and 11 came first, to see whether readers can follow |
| 4. Colour | 14, 15, 16 | Three lessons; four filters switched in step | M | A simplified Moog ladder has to be checked against ngspice and called simplified |
| 5. Motion | 17, 18, 19, 20, 21 | Five lessons; every drawing of the TB-303 and the MS-20 | M | The pitch converter is the hardest drawing outside the drums |
| 6. Machines | 22, 23, 24, 25 | Four lessons, the test, and links back from the articles | M | The test may show gaps in earlier parts |
| 7. Afterwards | – | The closing page, with the Solina’s article | M | A bucket brigade and FM need figures that aren’t netlists |

Steps 1 to 3 are built. Steps 3 to 5 lead to the MS-20's 12 drawings.

## Risks

- **Transistors** are the steepest part. Lessons 10 and 11 came before the rest of that page, to see whether readers can follow.
- **It turns into a course.** 25 lessons is the ceiling: a new idea replaces one or goes to an article.
- **Phones** may be too slow for some figures. Those calculate first.
- **History from second hand.** Where the original can't be opened, the lesson names nobody.

## Decisions

By Dean, 1 Jan 2027:

1. The first slice is built first. It shows whether the form works, not whether transistors can be taught this way.
2. He tries it himself. He has read some schematics, so whether a complete beginner can follow is still open.
3. The name is "How to make music with circuits". "How to read a synth" was too narrow.

Settled with the plan: six pages, one for each part; sums folded away; a line in the articles that leads to each finished lesson.
