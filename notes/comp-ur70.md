# Comp-Ur70: how it is made

A fast limiter based on the UREI 1176LN. One field-effect transistor (FET) turns the sound down. How to use it is in the [manual](../plugins/compur70/README.md).
The name: Ur for UREI, 70 for the date on its drawing, "1-9-70".
Diagram: [comp-ur70-flow.html](comp-ur70-flow.html); select a box for what the original does and what ours does.

**Why revision D:** the maker's drawing of it is the most legible of those with the low-noise preamplifier, and says that nothing important changed from C to D. The units that Universal Audio makes since 2000 are [said](http://eprints.hud.ac.uk/id/eprint/27391/) to follow D and E.

## Sources

| Source | Gives |
|---|---|
| UREI, [manual of the 1176LN](https://archive.org/details/Urei_1176LN_owners_manual), 60 pages: "the manual" | schematics of each revision ("the drawing" is D's), a log of changes, how to set the trimmers, printed curves of the four ratios, the figures |
| Sowter, [replacement transformers](https://www.sowter.co.uk/acatalog/VINTAGE-COMPRESSOR-TRANSFORMERS-J-to-Z.html) | turns and ohms of both transformers |
| Austin Moore, [All Buttons In](http://eprints.hud.ac.uk/id/eprint/27391/) (2012) and his [thesis](https://core.ac.uk/download/143472926.pdf) (2017) | measured distortion of a revision D and of a later unit |
| ToneTwist, [a real one with all buttons in](https://zenodo.org/records/10798151), recorded by Martínez Ramírez and others (CC BY-NC 4.0) | guitar and bass, dry and through it. Used only to measure with; nothing of it is here |
| ngspice, with [`fet_limiter_circuit.py`](../scripts/fet_limiter_circuit.py): the drawing typed a second time, on its own | what the whole circuit does |

We link the manual and copy nothing from it: no permission from the maker was found. Its parts are in [`circuits/compur70`](../circuits/compur70).

## The circuit

| Part | The drawing | Ours |
|---|---|---|
| Gain cell and preamplifier | 27 kΩ, then the FET from the sound to ground, and three transistors under feedback. Half of the sound goes back to the FET's gate, which cancels most of its distortion | the same parts, solved together at every step |
| OUTPUT, line amplifier | three transistors and a transformer whose windings are part of the feedback | its curve |
| Ratio buttons | two ladders of resistors: how much of the sound the side chain hears, and how many volts it must pass | solved once for each choice |
| Rectifier | four transistors that give the sound both ways up, two diodes | the amplifier's curve; the diodes by their equation |
| ATTACK and RELEASE | 25 kΩ and 5 MΩ round one capacitor of 0.22 µF | by hand |
| Meter | a second FET of the same kind, and two transistors | a table, and a VU meter's needle |

[The circuit solver](circuit-solver.md) solves what bends and remembers at once; what only bends is solved when the plug-in starts.
**The sound runs at twice the host's rate** below 80 kHz. The side chain hears the sound behind the cell, one step late, so the gate's volts go on by as much as they moved in the last step, as in [Comp-Ad72](comp-ad72.md#the-circuit).
**After a silence** it stands where the circuit comes to rest by itself, with the buttons and times that are set by then. So a button pressed in a pause isn't heard afterwards, and nothing hangs on how long the pause was.
**The delay** is 3.8 to 4.5 samples at 48 kHz up to 10 kHz. The host isn't told.

### Why all four buttons at once sound different

Each button picks one place on both ladders. All four short most of both, and the second ladder's foot is at the wiper that sets the FET's bias.

| | One button | All |
|---|---|---|
| Gate's volts at rest | −1.8 | −3.3 |
| What that does | the FET is about to conduct: it turns down at once | a loud sound must first bring the gate up by 1.5 V: it starts later, then falls fast |
| From −20 to −10 dBm in, the level rises by | 2.7 dB at 4:1, 0.7 at 20:1 | 0.7 |
| Third harmonic at 50 Hz, fastest times | −39 to −37 dB | −18 dB |

### What it remembers

The FET's gate has two sides. The side chain drives one; the other follows through 2.2 MΩ and a capacitor (C9), within about a second. So a loud stroke gets only half of its volts at first, and the rest as it lasts.
The level from which it rectifies follows the sound within a third of a second too (C19, C20, C21). Both make the release depend on what came before.

### When the buttons change during a sound

Each ratio has its own threshold, from −2 V to −7, and one capacitor of 80 µF (C21) holds it. A new button must first charge that. So going from 20:1 to 4:1 in a steady tone makes it up to 11 dB louder for about a third of a second, and from all buttons to 4:1 up to 6 dB. The circuit in ngspice does the same.

### What the drawing leaves open

| Question | Ours | Why |
|---|---|---|
| The FET, "13-0027", picked by the maker | 0.5 mA for a volt squared, shut at 1.8 V | with them the four printed curves come out within 0.35 dB rms; other pairs that were tried gave 0.33 to 0.41, so the curves don't settle it |
| R28, where a figure is written over another | 27 kΩ | 22 would make everything 1.5 to 1.6 dB softer. The manual's 45 ±1 dB of gain allows both |
| R31, struck through | in, 10 kΩ | what it does below 50 kHz is under 0.2 dB |
| R18 and R84, smudged | 180 Ω | E's drawing, and the volts at rest |
| The trimmers | by the manual's procedure: 1 dB turned down at rest, least second harmonic, needle at 0 and right at 10 dB | |
| The output transformer's 2 H | a guess | it shows below 20 Hz only |
| Resistors dashed or marked as picked at the factory (R30, R83, a second R46) | R30 as printed, the others left out | no values, or none that belong to D |
| A box marked UA4706 across the contact of 20:1 (S4A), picked at the factory | left out | no value is given. A resistor there would let the side chain hear more at the lower ratios, and turn down earlier |
| CR2 and CR3, FD 333, diodes that leak little | our general small diode | no data sheet was used. What leaks goes through RELEASE: with ours the gate rests up to 0.02 V lower with the slowest time than with the fastest (−1.848 and −1.824 V) |
| What full scale in music software is | a peak of 13.8 V, so −18 dB is +4 dBu | the same as in Comp-Te62 and Comp-Ad72 |

## Against ngspice

**Levels:** dBm out for 1 kHz at −40, −30, −25, −20, −15 and −10 dBm behind INPUT.

| | In ngspice | Ours |
|---|---|---|
| 4:1 | 5.0, 14.9, 18.8, 20.6, 21.9, 23.3 | 5.0, 15.0, 18.9, 20.6, 21.9, 23.3 |
| 8:1, the last three | 22.5, 23.2, 24.0 | 22.5, 23.2, 24.0 |
| 12:1, the last three | 23.5, 24.0, 24.4 | 23.5, 24.0, 24.5 |
| 20:1, the last three | 24.9, 25.5, 25.7 | 25.0, 25.5, 25.7 |
| All buttons | 6.0, 16.0, 21.0, 22.6, 22.9, 23.4 | 6.1, 16.1, 21.1, 22.7, 23.0, 23.4 |

**Thresholds:** ours begins to turn down (by 1 dB) at −25.2, −21.9, −20.6 and −18.8 dBm. The manual prints −30, −26, −25 and −24, ±2 dB, so ours are 4 to 5 dB higher. That manual is for revision H, and its log of changes says "threshold lower by 6 dB" at revision G. That would explain it; no threshold of a D was found.

**Times,** in milliseconds to 63 and 90 % of the way in dB:

| | In ngspice | Ours |
|---|---|---|
| 4:1, ATTACK fastest | 0.07, 0.56 | 0.07, 0.56 |
| ATTACK in the middle | 1.43, 4.19 | 1.42, 4.08 |
| ATTACK slowest | 2.43, 6.71 | 2.43, 6.70 |
| 20:1, fastest | 0.05, 0.06 | 0.03, 0.05 |
| All buttons, fastest | 0.06, 0.09 | 0.06, 0.16 |
| RELEASE fastest | 53, 124 | 53, 124 |
| RELEASE in the middle | 377, 964 | 377, 963 |

The manual's "less than 20 microseconds" to 800 is the time of the side chain's capacitor; through the whole loop it takes longer.

**Distortion** at −15 dBm behind INPUT, OUTPUT 6 dB down, fastest times: third harmonic in dB below the tone.

| | In ngspice | Ours |
|---|---|---|
| 4:1, 50 Hz | −37.4 | −37.3 |
| 20:1, 50 Hz | −38.8 | −38.7 |
| All buttons, 50 Hz | −18.4 | −18.3 |
| All buttons, 1 kHz | −41.6 | −41.4 |

Second harmonics are within about 1 dB.

**The first half millisecond** after a jump: the gate's volts within 0.02 V with one button, and within 0.05 with all, where they rise by 2.9.
**When the buttons change** in a steady tone: within 0.7 dB from 6 ms on. In the first milliseconds as much as 2 dB apart, because how the contacts go over is a guess in both: ours take 4 ms.
**Bass:** at 20 Hz the harmonics above −51 dB are within 2 dB. Ours is 0.4 dB softer there, because the real output transformer lifts the lowest bass a little and a curve doesn't.

**Clipping:** the same up to +25 dBm out. Above, ours is softer, by 0.8 dB at −17 dBm behind INPUT and 3.6 dB at −10: a real amplifier's capacitors move when it clips, and a curve's don't.
**The meter** is within 0.002 of its swing.

## Against recordings of a real one

The unit is the 1176LN inside a Universal Audio 6176, a later make that is said to follow revisions D and E. It had all buttons in and both times at their slowest; INPUT was at 4 and OUTPUT at 7. How many volts the sound had isn't said. [`fet_limiter_recording.py`](../scripts/fet_limiter_recording.py) tries INPUT from −42 to −18 dB and keeps what fits best, in ten seconds each of two guitars and two basses. dB rms off, by octaves and moments, and in loudness alone (blocks of 50 ms):

| | Guitar 6 | Guitar 7 | Bass 1 | Bass 2 |
|---|---|---|---|---|
| The dry sound | 4.8, 3.9 | 4.0, 3.8 | 5.1, 3.9 | 4.6, 3.8 |
| **Ours, all buttons** | **2.2, 0.8** | **1.0, 0.7** | **2.5, 1.0** | **2.1, 0.9** |
| at INPUT | −32 dB | −31 dB | −33 dB | −33 dB |
| Ours, the best single button | 3.6, 2.6 | 2.5, 2.4 | 4.1, 2.6 | 3.6, 2.7 |

So the recordings tell all buttons from any single one, and all four passages put INPUT at nearly the same place, though each was fitted by itself.

**Where it differs:**

- **The real one is dirtier on bass.** Its octave at 1 kHz is 3.8 dB louder than ours in bass 1 and 1.8 in bass 2; the guitars agree there within 0.2. Something in it bends more than in ours. We didn't tune ours to it.
- **RELEASE isn't certain.** The recordings' description gives "10" for it and calls that the slowest. With INPUT fitted anew for each, ours fits better by octaves with RELEASE at 5 than at its slowest: by 0.1 to 0.2 dB on the guitars, and 0.8 to 0.9 on the basses. By loudness it is a draw, within 0.05 dB.
- **Treble agrees.** In the loudest third of each passage the real one seems to have 2 to 4 dB more at 8 and 16 kHz. That is the recording itself: 6 to 9 of the 156 blocks there stand at digital full scale. Without those the gap is 0.0 to 0.5 dB.
- **ATTACK can't be told** from these: at its fastest the fit changes by 0.2 dB or less.

**What this doesn't show:** single buttons, fast times, and how a revision D made in the 1970s behaves. Moore measured one: for instance 2.49 % distortion in all at 50 Hz, 20:1 and the fastest times, where ours has 1.9 %; his levels aren't ours.

## What was checked

- **Loud noise** with every knob jumping, twelve different runs at each of four rates: no sample missed. But it does miss some with steady white noise at full scale, INPUT full up and ATTACK off: about 350 of 96,000 steps, and the sound stays in bounds. There the solver goes round in circles between two transistors that are both full on. A limit of 12 V behind INPUT, +21 dBm, keeps that rare.
- **A microvolt** more or less is at most −136 dB at the output, so nothing howls. With nothing coming in, turning the knobs stays below −110 dB, and the thump of changing the ratio below −77 dB; the original's buttons thump too.
- **Every rate from 8 to 384 kHz** gives the same levels within 0.05 dB.
- **What folds back,** the worst of eleven tones at 44.1 kHz: 53 dB below the tone when limited and 34 with all buttons (both at 11 kHz), and 26 in clipping (at 15 to 19 kHz). Most other tones are 20 dB better when limited.
- **Planted faults:** of thirteen wrong parts and wrong steps, the tests catch all.
- **Left out:** hum and hiss, the transformers' distortion in the bass, three small capacitors that act above 20 kHz (C2, C11, C13 to C15).

## What it costs

Shares of one core of an M5 Pro, in stereo, in a release build:

| | Silence after a sound | A chord | Drums | White noise above full scale |
|---|---|---|---|---|
| 48 kHz, as it opens | 4.2 % | 4.1 % | 5.4 % | 9.2 % |
| 48 kHz, all buttons, loud | 4.4 % | 4.0 % | 5.7 % | 13.0 % |
| 96 kHz, as it opens | 4.0 % | 3.9 % | 5.6 % | 10.6 % |
| 96 kHz, all buttons, loud | 4.3 % | 4.0 % | 5.8 % | 15.7 % |

The slowest block of 64 samples took 62 %, in noise at 96 kHz; in drums 14 %. Before the first sound, and when nothing has come in for 10 s, it rests and costs nothing. Measured with `what_shunt_costs`, while the Mac had other work.

## Not checked

Nobody has listened to it or tried it in Logic.
