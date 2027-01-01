# Drum-R83: how it is made

A drum machine based on the Roland TR-909 of 1983. Its seven analogue drums are solved from their circuits; its hi-hats, crash and ride are our own sounds, played as the original plays its memory chips. How to use it is in the [manual](../plugins/drumr83/README.md).
Diagram: [drumr83-flow.html](drumr83-flow.html); select a box for what the original does there and what ours does.

## Sources

| Source | Gives |
|---|---|
| Roland, [TR-909 Service Notes](https://archive.org/details/synth_Roland_TR-909_service_notes), 15 June 1984: "the notes" | every voice's circuit, the changes in later units, and pictures of each sound on an oscilloscope with all knobs in the middle |
| Rob Roy Recordings, [Roland TR-909 Sample Set](https://aminet.net/package/mods/smpl/tr-909), 1995: "the recordings" | 160 sounds of one unit from its mix output, with the knobs' positions in the file names. Free to copy whole and unchanged, not for profit, so none is here |
| Roland, [TR-909 Owner's Manual](https://archive.org/details/synthmanual-roland-tr-909-owners-manual) | shuffle, flam, accents, scales, note numbers |
| lemus.dev, [RO-Drums-909 guide](https://lemusdev.org/ro-drums-909/guide) | how long the eight flams are and how late the seven shuffles. It is the manual of a software emulation, so not measured on an original, nor by us |

## The drums

Each analogue voice is split where the original has a point that nothing after it can push back at: envelopes, oscillators, and what is heard. The transistors that open a sound (Q6, Q12 and so on) are in both of the parts that they join, because their bases take current from the envelope.

| Drum | Solved by [the circuit solver](circuit-solver.md) | Done as sums | Code |
|---|---|---|---|
| Bass drum | envelopes; rounding diodes, click, output | the triangle oscillator | [`bass.rs`](../plugins/drumr83/src/kit/bass.rs) |
| Snare | envelopes; rounding diodes; the noise's two filters | two triangle oscillators | [`snare.rs`](../plugins/drumr83/src/kit/snare.rs) |
| Toms | envelopes; rounding diodes, output; the noise that they share | three triangle oscillators each, and Q17 | [`toms.rs`](../plugins/drumr83/src/kit/toms.rs) |
| Rim shot | all of it: three filters that ring, and the diodes that bend them | nothing | [`rim.rs`](../plugins/drumr83/src/kit/rim.rs) |
| Hand clap | the noise's filters, the room, output | four comparators and the capacitors that they switch; the amplifier's law | [`clap.rs`](../plugins/drumr83/src/kit/clap.rs) |

The parts, their values and how they are joined are in [`circuits/drumr83`](../circuits/README.md), one list for each drawing. The code reads them, for the sums too, and `python3 scripts/drumr83_circuits.py parts` holds their values against the netlists for ngspice, which were typed on their own. Not in a list: the noise generator's shift register, the converters' chains of resistors and the mixer.

**The oscillators** are a Schmitt trigger and an integrator that chase each other. Between two turns there is nothing to solve, so ours turns between two samples, where the solver would round the moment to one.

**The envelopes** are solved at every sample from the trigger until 10 ms after it ends. Then their capacitors only run down, so the same circuit is solved 12,000 times a second with straight lines between. This more than halves the cost of a beat, and what differs from ngspice changes by at most 0.1 dB.

**The oscillators start alike.** On each stroke from rest the toms' begin at 0 V, where the original's run freely and begin wherever they are. A second netlist, typed by another reader of the notes, with free oscillators in ngspice differs from ours by 11.6 dB below the sound for the low tom and 17.8 for the high one.

**Q17, which charges the toms' envelopes,** is a source with its current's limit, and R96. As a solved transistor it left samples without an answer when a soft stroke followed a loud one.

### Where the drawing leaves a question

| Question | The sources | Ours | Why |
|---|---|---|---|
| How well do the transistors that open a sound work backwards? | not in the notes | two gains fitted to the snare's recordings: 3.3 for those marked (S), 60 for Q47 and Q48, which open its noise | 3.3 gives the balance of noise and body: with 2 the noise is 5 dB louder against it, with 5 it is 4 dB quieter. 20 to 100 for the noise's two fit about equally, and with 3.3 there it is 9 dB quieter and doesn't hold. All are of one type, 2SD1469, so one gain should do for both; what else differs isn't known. The notes' pictures would need 1.1 for their volts; then every voice but the clap is about 2.7 times as loud. LEVEL hides that |
| Hand clap: does R226 join the wire to R222? | drawn with a dot | no, only R221 and Q40's base | with it Q40 never lets go in time, and the last of the four bursts, which the recordings have, can't come |
| Rim shot: R417 | 12 k, then 3.3 k in later units | 3.3 k | the later value, as for the other changes. The recorded unit may be an older one: with 12 k the bands from 320 Hz to 5 kHz are within 2.3 dB of its rim shot, with 3.3 k within 5.6 |
| Snare: R258, which starts its first oscillator | no value | 1 M | its twin in the second one, R267, has it |
| Accent volts | a converter from 0 to 5 V; the numbers sent to it aren't given | 1.65 V plain and 5 V accented; hi-hats and cymbals 4.04 V plain | the pictures of both strokes. With 1.65 V the metal sounds would be 16 dB below their accented strokes, where a picture shows 4.6 |
| Which side is left? | two pages name the mixer's sockets the other way round | the page of the output sockets decides: low tom and ride to the left | that page has the printed output's own name |

## Hi-hats, crash and ride

The original has recordings in memory chips: 32,768 samples of 6 bits for both hi-hats together, and as many each for crash and ride. They are Roland's, so ours are calculated when the plug-in starts: fourteen tones in each third of an octave, placed by a fixed rule, with a noisy start.
How loud each third of an octave is, in whole decibels, and how fast the sound falls come from measuring the recordings; the waves themselves are ours.

From there on it is the original's way: a clock that has nothing to do with the host's reads the memory (30 kHz for the hi-hats, 28.8 to 71 kHz by TUNE for the cymbals), the 64 steps stay a staircase, a pair of transistors turns the envelope into a current, a third turns the sound down with it, and two low-passes round it.
The cymbals' envelopes are staircases of 64 steps too, made from the memory's own address, so TUNE changes their length with their pitch.

**Loading your own recordings isn't possible.** `synth-samples` holds Sample-F83's kind of sound: 8 bits, up to 16,384 samples, kept in the project. Hi-hats need twice that in another format, and a panel to choose them.

## The pattern

It uses the grid and the clock of Drum-Ob80 and Drum-L82 ([how those work](sampled-drums.md)), with rows for ACCENT and FLAM.

| | The original | Ours |
|---|---|---|
| Accent | one row for all drums (Total Accent), and a normal or accented stroke on each step for bass drum, snare, toms and closed hi-hat | the row only; keys and pads give every strength between |
| Flam | written for bass drum, snare and toms, each by itself | one row, which adds rim shot and clap. A plain stroke comes first and the step's own 16 to 48 ms later |
| Shuffle | seven settings; at 1/32 only four of them differ | seven at both scales: every second sixteenth comes 0 to 6 parts in 24 of an eighth late |

## What was checked

By the tests in `plugins/drumr83/src`, the checks in `plugins/drumr83/checks.sh`, [`drumr83_circuits.py`](../scripts/drumr83_circuits.py) and [`drumr83_recordings.py`](../scripts/drumr83_recordings.py):

**Against ngspice,** a simulator that shares no code with ours, from netlists typed on their own, with a tone of 1100 Hz in place of the noise. How far what differs is below the sound over the first 60 ms, at two to four settings with and without accent:

| Bass drum | Snare | Low tom | Mid tom | High tom | Rim shot | Hand clap |
|---|---|---|---|---|---|---|
| 15.6 to 19.2 dB | 14.7 to 17.3 dB | 17.2 to 20.3 dB | 16.3 to 20.1 dB | 14.9 to 20.5 dB | 19.6 to 21.1 dB | 21.2 dB |

Loudness is within 0.4 dB everywhere. Most of the rest is timing: the oscillators' periods differ by a fraction of a percent. For the clap two readings are left out, at the trigger and where its window shuts, because it jumps there by 10 V within microseconds.
Hi-hats, crash and ride, from their converters on and with dice in place of the memory's sounds: ours are 0.3 to 0.7 dB louder, mostly because the sums leave out that the transistor that turns them down loads the converter's 22 Ω (F-1699). With that taken out, what differs is 30 to 40 dB below the sound. Op-amps are ideal in both; real ones would change the crash most, by 13 dB below it (F-1700).

A second netlist, typed by another reader of the notes, agrees on every part and on loudness within 0.25 dB. At other knob positions it puts the high tom's difference at 10.6 dB, nearly all of it timing. The transistors' forward gain is 210 in the solver and 300 in ngspice.

**A second stroke** 30 to 120 ms after the first is as much louder or softer than it as in ngspice: within 0.5 dB over the first 9 ms for bass drum, snare, low tom and rim shot. The clap opens much quieter then, in both: over its first 3 ms by 15, 14 and 22 dB in ngspice after 30, 50 and 80 ms, by 14, 12 and 21 in ours, and hardly after 120.

**Against the recordings,** all knob positions from the lowest to the highest, with ours set equally loud:

| | Files | Strongest pitch, ours over theirs | Time until 99 % of the energy has passed | Octave bands within 20 dB of the loudest differ by |
|---|---|---|---|---|
| Bass drum | 23 | 1.07 to 1.15, median 1.09 | 0.93 | 0.3 dB, nine in ten by less than 1.2 |
| Snare | 52 | median 0.99 | 1.02, but 1.4 with SNAPPY at 3 of 10 and TONE at its end | 1.0 dB, nine in ten by less than 2.1 |
| Low, mid and high tom | 16 each | medians 0.98, 0.96 and 1.00 | 0.95, 1.02 and 1.01 | 0.7, 0.6 and 0.8 dB, nine in ten by less than 2.0 |
| Hand clap | 1 | — | 0.91 | 0.3 dB, nine in ten by less than 1.2 |
| Rim shot | 1 | 0.99 | 1.11 | 2.3 dB, but 13 dB less between 80 and 160 Hz |

- **The bass drum is about 9 % higher than the recorded one.** Nothing on the drawing explains it: C14 and R59 set the pitch, and parts with 5 or 10 % of tolerance, which the notes don't give, could. Ours keeps the printed values.
- **With SNAPPY at 3 of 10** the snare's noise is 3 to 5 dB louder above 2.5 kHz than the recording's, and it lasts longer; at 7 and 10 it is within about 2 dB.
- **Most files of the set have a second header** of 22 samples, one of 48, where the sound should begin, at up to full scale. The script takes it off.
- **The rim shot's low end** isn't explained. The recording has more of it than the circuit gives.
- One unit of unknown age, recorded in 1995. The hi-hats and cymbals weren't compared, since they are other sounds.

**What could throw it off:** strokes of any strength after any other, knobs that jump, noise and triggers from a microvolt to 30 V, 44.1 to 384 kHz. Every sample was solved. After a reset or at the end of the last sound it is silent and rests.

**Steps and folding:** at 48 kHz the drums are solved at 96. Against steps eight times as fine, what differs up to 20 kHz is 40 dB below the sound or less, for the clap 21 dB: its bursts start at the nearest sample.

**What it costs,** in % of a core at 4 GHz, before written code worked out the whole sample (about a quarter more than now): cycles of a second of pattern at 48 kHz and 124 BPM, least of three runs of the plug-in, loading taken off:

| Nothing sounding | Usual beat (bass drum, clap, hi-hats) | The same, FINE | Beat with snare and toms | Every drum on every step |
|---|---|---|---|---|
| 0.4 | 2.8 | 4.8 | 5.6 | 15 |

One drum on every step takes 0.8 for hi-hats and cymbals, 1.5 for the clap, 1.8 for the rim shot, 2.3 for the bass drum, 2.7 for the snare and 3.4 to 3.5 for each tom. On a busy Mac, whose cores run at about 2.3 GHz, the patterns that come with it take 4 to 11 %, and every drum eight times a second 21 to 24 (F-1033).
Only a pattern with nearly everything on nearly every step passes 10 %. The circuits after the oscillators of toms and snare take most of that, at every step of 96 kHz; solving fewer of their parts together would make it cheaper.

**In a browser** (`web/test.mjs` in Chrome) it opens, a key is heard, and START/STOP starts and stops the pattern. The metal sounds are made one after another there, because a browser has no threads.

**Not done:** nobody has listened to it. It hasn't been opened in Logic, or compared with a second unit.
