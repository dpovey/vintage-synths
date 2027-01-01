# Organ-Vo66: how it is made

A synth based on the Vox Continental, the transistor organ, in its American version V301H. Every key leads generators that always run to the drawbars, and one preamplifier follows for all. How to play it is in the [manual](../plugins/organvo66/README.md).
Diagram: [organ-vo66-flow.html](organ-vo66-flow.html); select a box for what the original does and what ours does.

The name: Vo for Vox, 66 for the year of the version whose drawings we have. Thomas Organ built it in Sepulveda from [early 1966](https://www.combo-organ.com/Vox/), and the Powerhouse Museum dates [its V301H](https://collection.powerhouse.com.au/object/612570) 1966 too. JMI's British original came out in 1962.

## Sources

| Source | Gives |
|---|---|
| [Thomas Organ's service manual](https://combo-organ.com/Schematics/VoxContinentalV301H.zip) for the V301H, three sheets: "the sheets" | every part of a generator card (156-009550), of the drawbars, tone filters and preamplifiers (156-009546), and of the vibrato and supply (156-009547) |
| [JMI's diagrams](https://www.voxac30.org.uk/vox_continental_circuits.html) for the British one, among them the wiring list TO/065 of 1966, and its ["Theory of Operation"](https://www.voxac30.org.uk/vox_continental_theory_operation.html) | which generator each contact leads to; that an open contact is earthed; its own supply, 8 V |
| [Combo Organ trouble shooting guide](https://www.combo-organ.com/Combo%20Organ%20trouble%20shooting%20guide.pdf) | the coils' ohms, and a V301H card's waves on an oscilloscope |
| [N. Dickinson's redraws](https://combo-organ.com/Schematics/VoxContinental300.zip) of the later Continental 300 | its keys' contacts, as a second look. Its generators are chips, which we don't follow |
| [A demonstration](https://commons.wikimedia.org/wiki/File:Vox_Continental.ogg) by Ritchie333, CC BY-SA 4.0 | nothing that we could use: [see below](#recordings) |

## From key to socket

| Part | The original | Ours |
|---|---|---|
| **Twelve generator cards,** C to B | an oscillator with a coil, a transistor that makes it square for the highest octave, and six flip-flops that halve it, one after the other. Behind each of the seven, a resistor and two capacitors take the top off | every card solved part by part, 14 transistors in one piece, until its waves repeat. We keep their harmonics up to 20 kHz and play those |
| **Key contacts,** four under each key | one for each footage, and a fourth that leads up to four high notes to the mixture | the same, from the wiring list. Each closes at a moment of its own |
| **Four drawbars** | wipers on one row of resistors | worked out exactly: a share of each drawbar's current, and the resistance beside it |
| **First amplifier** | a transistor with feedback | solved part by part, two steps a sample |
| **Two tone drawbars** | wipers on a second row. Behind FLUTES three resistors and two capacitors, a low-pass; behind REEDS resistors only | in the same circuit |
| **Second amplifier** | like the first, with a trimmer in its feedback | in the same circuit |
| **Swell pedal** | a pot | a factor behind it, squared, so that loudness goes evenly with the foot: our choice |
| **Vibrato** | one transistor whose output comes back through three capacitors, and a follower, on a wire to all twelve oscillators | solved part by part, every 32 samples |

**What makes it sound as it does:** the lower five waves of a card are close to squares, so they have little of the even harmonics: the second is 23 to 26 dB below the first. The highest two aren't: they have 12 to 22 dB. REEDS lets that through as it is, and FLUTES is 11 dB down at 800 Hz against 50 Hz.

### Why the waves can be kept

A card never knows which keys are down: a key's contact leads its resistor either to a drawbar or to earth, and the row is at most 5 kΩ against the contact's 100. So each output has one wave, at one pitch, for good. Only the vibrato changes a card, and it moves the pitch by 1 %.
All seven waves of a card keep their places against each other, as all come from one oscillator. The twelve start at chance places when the synth is loaded.

### The vibrato

The wire goes to the base of each oscillator. We held it at −2, −1, 0, +1 and +2 V from where it rests and solved all twelve cards each time. The curve through those gives the semitones while you play. At the same volts the cards go different ways, from 12 to 17 cents, as they have different coils and capacitors.
The wire's load is simplified: 56 kΩ to ground for each card, where the real one leads to a transistor's base. With solved cards on the wire, ngspice gives 11.5 cents either way on A and 16.2 on D♯, where ours has 12.5 and 14.7. The sheet marks R23 and R26 in this oscillator "TAILORING": we take that as chosen for each organ, so depth and speed will have differed from one to the next.
SPEED is the sheet's 6 kΩ trimmer, of which we leave the last 1 kΩ out: with none of it left the oscillator stops. 0.37, where it opens, is the middle of the trimmer's way, and 6.6 turns a second.

## What the sheets don't say

| Question | Ours | Why, and what it changes |
|---|---|---|
| **B's C5 and C6** | 5.6 nF | the table prints 0.0015 µF, about a quarter of A♯'s 0.0056. With the coils of that group it would be nearly an octave sharp |
| **L1's unit,** 300 for C to F, 200 for F♯ to B | ohms | others measured 345 Ω on the first kind and 225 on the second. As millihenries neither would be in tune: the circuit needs 203 to 170 mH for C to F, and 183 to 146 for F♯ to B |
| **How closely the coil's halves are joined** | 0.99 | assumed, for one winding with a tap. At 0.5 and 0.9 the lower six waves change by at most 1 dB. At 0.9 what they don't share rings near a harmonic, and some cards are bent upwards by either sign of the vibrato |
| **The transistors,** given by the maker's numbers | 2N2924 in the oscillator and 2N2923 elsewhere on the card: a repairer's reading of their colour dots, which we have second-hand | on the A card, with half the gain or ten times slower, the pitch moves by at most 5 cents, and the harmonics of the lower six waves by 0.6 dB. Those of the highest move up to 8 dB where they are weakest |
| **The charge in the transistors,** which decides whether the flip-flops count | 14 pF from base to emitter in the oscillator's two, 100 pF in the flip-flops', and 6 pF from base to collector in all | **fitted** to ngspice's transistors with the charge that small ones of that time hold (8 and 6 pF, and 50 ns to leave saturation). Without any, F♯'s flip-flops skip pulses, in ngspice too, and give 50 cycles for each of the lowest where there should be 64. 20 pF fits the waves still better, but then F♯ and G miscount at 10 V, where transistors with charge don't; with 100 they count as those do up to 10 V, and the waves are within 0.012 V |
| **The supply** | 7.5 V | the sheet has a Zener diode without its volts, and a transistor that follows it. A repairer names a diode of 8.2 V; the transistor takes 0.7 of that. JMI says 8 V for its own. An oscilloscope picture of a card speaks for 8 V too ([below](#what-was-checked)). At 8 V all waves are 0.6 dB higher and the pitch moves by 1 cent |
| **The resistors at the key contacts** | 100 kΩ | **assumed.** 47 kΩ changes harmonics by at most 2.4 dB, 220 kΩ by 1.8; but it also decides how much reaches the first amplifier, and so how soon chords bend it: 47 kΩ brings 3 to 5 dB more |
| **When a key's contacts close** | within 6 ms, each key differently | **assumed** |
| **The gain trimmer,** 250 kΩ | a fifth of the way | **our choice:** ten keys with all drawbars out then come close to what the second amplifier can give, about 3.7 V |
| **The vibrato's common wire** | ground | the sheet draws no ground there, and it wouldn't work otherwise |
| **The switch marked "MAINS"** there | the vibrato's | it shorts the 1 MΩ that keeps the vibrato off the wire |

`scripts/organ_circuit.py doubts` has the numbers of the first column's transistors, coil, resistors and supply.

### Where sources disagree

- **Pitch of the 8' drawbar.** The wiring list makes the lowest key's 8' the C below middle C, MIDI 48, and the guide's oscilloscope has a D♯ oscillator at about 4,850 Hz, which fits it (4,978). JMI's booklet says an octave higher in one sentence. We follow the list.
- **The highest key.** By the list, the 2' of the 49th key and the 1' of the 37th would need a C above the highest; both repeat that one. The 300's redraw has an eighth output on its C card, and a Wikipedia article a generator of its own for the lowest C. We follow the list.
- **A card's sheet has C3 in its list of parts but not in the drawing.** We take the unlabelled capacitor into each flip-flop for it.

## The British version

Compared by reading, not by solving. It is the same organ in its plan: twelve cards, drawbars, two tone filters, the same wiring list. What differs in JMI's diagrams:

| | V301H | JMI |
|---|---|---|
| Transistors | silicon NPN, positive supply | germanium PNP (OC71, AC113 and others), negative supply |
| Oscillator | a coil with one tap | a coil with four ends |
| Dividers | no trimmer | a trimmer for the bias on every card |
| Vibrato | two transistors, speed only | three, with speed and depth |
| Percussion | none on the sheets | an option, OS/063 |
| Tone drawbars' tips | white and red | other colours on photographs |

The capacitors that take the tops off are grouped by the same twelve notes, so we expect a tone close to ours. That isn't checked.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Solve the generators while playing? | no | a card needs 8 million steps a second |
| Solve the preamplifier while playing? | yes | ten keys bend it audibly, and every drawbar loads the next |
| Keys beyond the 49 | the rule goes on: below MIDI 48 the lowest wave is halved again; above 96 a drawbar is silent where the generators end, at B8 | the original has no such keys |
| Percussion | left out | not on these sheets |
| As an oscillator in Frankensynth-26 | not yet | its waves would have to move to a shared crate |

**Cost,** in processor time of one core of an M5 Pro, with the vibrato on, by the test `what_it_costs` on a busy machine:

| | At 48 kHz | Its slowest 32 samples | At 192 kHz | Its slowest |
|---|---|---|---|---|
| No key | 0.1 % | 0.4 % | 0.3 % | 7 % |
| One key | 2.1 % | 4 % | 3.0 % | 15 % |
| Ten keys, all drawbars out | 3.5 % | 7 % | 5.7 % | 22 % |
| 61 keys | 4.6 % | 8 % | 9.4 % | 32 % |
| 61 keys struck again and again | 5.1 % | 14 % | 10.7 % | 33 % |

Two things keep the last row down. Contacts close only at some 5,500 moments a second, at 48 kHz every 8th sample, so that many keys at once don't cut a block into single samples. And from 88.2 kHz on the preamplifiers take one step a sample, not two.

## What was checked

By the tests in `plugins/organvo66/src`, `scripts/organ_circuit.py` and `plugins/organvo66/checks.sh`, against ngspice, a simulator that shares no code with ours, from a netlist typed from the sheets:

| | Agreement |
|---|---|
| **All twelve cards,** tuned by our solver | 0.9 cents, and 64 cycles of the oscillator for each of the lowest flip-flop. Of the lower six waves, the first harmonic within 0.03 % and the next seven within 0.5 dB; of the highest, 0.8 % and 0.8 dB |
| **Vibrato's pull** on D♯ and A, at ±1 and ±2 V | 0.4 cents |
| **Vibrato's oscillator** at three speeds | 0.1 % in speed and in volts |
| **Preamplifiers, soft,** six settings of the drawbars | 0.1 dB from 50 Hz to 3 kHz, 0.3 at 6.4 kHz; FLUTES 1.1 at 12.8 kHz, where it is 55 dB down |
| **Preamplifiers, loud,** seven tones of 0.05 to 2 V, at both transistors | 0.3 % in level, 0.7 dB in harmonics 2 to 4 |
| **Parts** | the preamplifiers' netlist and the typed one have the same parts, but for the two rows of resistors, which ours reduces to their sums: 0.00 dB apart |

And of the whole, in the sound itself: each of the 49 keys on each drawbar alone is as loud as its card and the drawbars make it, within 0.1 dB; octaves stand in step within 2 degrees; two contacts on one generator count twice; the vibrato, PREAMP GAIN and the sustain pedal are heard; and after a chord it goes to rest from below −100 dB. Each of these tests was seen to fail with its fault planted.
Also: all 128 keys at once without a missed sample, every contact against the wiring list, octaves in step while keys are struck again and again, no difference between block sizes, the same level from 22 to 192 kHz, and what folds back 94 dB below the first harmonic for the highest key at 44.1 kHz.
The guide's oscilloscope shows a D♯ card's square from about 0.1 to 7.3 V; ours goes from 0.08 to 6.7. That card's supply was nearer 8 V than our 7.5, which one diode or one oscilloscope can be off by.

## Recordings

Ours is compared with no recording. One under a licence that lets us use it was found, [the demonstration](https://commons.wikimedia.org/wiki/File:Vox_Continental.ogg) named above, 41 s of a version not said. It has no passage that one could measure: where a low A seems to be held alone, other notes lie over it, and its third harmonic reads anything from −19 to −1 dB as the window moves. Freesound, the Internet Archive and Zenodo had nothing else that could be used, and we found no published measurement of such an organ's spectrum. Nobody has heard ours against a real one or tried it in Logic.
