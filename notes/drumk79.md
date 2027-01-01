# Drum-K79: the Korg KR-55's circuits, with rhythms of our own

How Drum-K79 makes its drums and keeps its rhythms, what each drum was measured against, and [how it came out](#how-it-came-out). It is based on the Korg KR-55 (1979): analogue circuits
played by 48 preset rhythms, with an intro and a fill for each group. Diagram: [drumk79-flow.html](drumk79-flow.html); select a box for what the original does there
and what Drum-K79 does.

## Decisions

| Question | Choice | Why |
|---|---|---|
| How is a drum made? | from its circuit, with the values printed in Korg's drawings but for [a few set to a recording](#what-we-set-to-the-recording); no samples | A calculation of the drawn circuits already agrees with a recorded unit ([below](#targets)) |
| Whose rhythms? | our own: 16 groups with A, B and C, an intro and a fill each | Korg's are in a ROM. They are neither copied nor transcribed |
| How does a rhythm run? | like the original: steps, swing, intro and fill work as [described below](#rhythm) | That is much of how it plays |
| Can users write patterns? | yes, with Drum-R80's steps: A, B and a fill of up to 16 steps | The original can't; it is a switch, apart from the original's controls |
| What does the original's front keep? | six balance knobs, volume, tempo, swing with its switch, 16 rhythm buttons, A/B/C, start/stop, intro/fill in | All it has. A group of drums shares a knob, as there |
| What is added, and where? | tune, decay and level for each drum, velocity, own steps, separate outputs: on a strip of their own | The original can be played without looking there. In the middle, each TUNE, DECAY and LEVEL changes nothing |
| Does velocity count? | only with its switch on | The original strikes every drum equally hard. With the switch on, 64 is as loud as a step |
| What is shared with Drum-R80? | the clock that turns a song's position into steps, the op-amp and diode blocks, the oversampling | The clock gained swing for it. The other synths' 448 patches and 21 starting sounds render as before, to the bit |

## Three kinds of circuit

- **A filter that rings when it is struck** (bass drum, snare's body, toms, congas, rim shot, claves, the cymbal's low part). An op-amp with a bridged T in its feedback. All seven are one
  piece of code whose state is two capacitors and the op-amp's output, held between the supply's limits. Holding it matters: rim shot and claves are driven far past the limits. The op-amp has the drawn one's
  speed, gain 1 MHz / f. The high tom's filter by itself rings 0.7 % lower for it, and by as much whatever is across it, so a correction worked out beforehand holds at one loudness only: it left the high conga 0.7 % sharp while loud.
- **Two transistors on top of each other** (cymbal, both hi-hats, cow bell). The upper one is switched by metal tones and the lower one lets through what an envelope says.
- **A transistor used as a resistor** (the snare's wires, the congas' slap). An envelope at its base decides how much noise reaches the mixer. Each is one circuit for the [solver](circuit-solver.md), from the line that strikes
  the drum to its output amplifier. Two things that are easily left out count there: the line's 300 Ω, which stroke and noise share, and the output amplifier's speed. Behind the snare's transistor that amplifier's input is not a
  ground but some 2 kΩ with 75 mH across. With an ideal amplifier 360 to 720 Hz was 6 dB strong and the first fall took 58 ms for 38.

The metal tones come from eight square-wave oscillators, paired by exclusive-or gates. In the upper transistor they turn into on and off again, at moments that depend on a charge which
drifts between edges. Those moments are calculated exactly rather than sample by sample, and each edge is then rounded, so that little folds back below half the sample rate.

How finely they are calculated, live and in a bounce, is as [in Drum-R80](drum-machine.md#steps).

## Targets

*Drawn* is a calculation of the circuit as printed, all knobs full, by a solver that shares no code with the plug-in ([drumk79_circuits.py](../scripts/drumk79_circuits.py), 1 µs steps, transistors and
diodes by their equations); the hi-hats, whose transistors switch too fast for that, by ngspice. *Recorded* is one unit from 2019: bought single hits that are not in this repository, each scaled to its own peak. Times are from the start until the energy in
5 ms was last above −10, −20, −30 and −40 dB of its highest, without what lies below 90 Hz except for the bass drum.

| Drum | Pitch, Hz: drawn | Recorded | Times, ms: drawn | Recorded | Volts, drawn |
|---|---|---|---|---|---|
| Bass drum at 10, 50, 100 ms | 69.1, 58.6, 58.0 | 67.0, 58.1, 57.4 | 60, 112, 164, 216 | 59, 103, 138, (fades out) | 3.1 |
| Snare at 10, 50, 100 ms | 253, 256, 247 | 241, 243, 237 | 38, 82, 102, 122 | 35, 73, 107, 124 | 4.7 |
| Low tom at 10, 50, 100, 200 ms | 150, 146, 143, 135 | 151, 145, 143, 135 | 74, 148, 224, 302 | 80, 158, 237, 319 | 3.6 |
| High tom, same times | 197, 195, 192, 188 | 199, 197, 193, 189 | 54, 110, 168, 228 | 58, 119, 181, 254 | 1.8 |
| Low conga at 10, 50 ms | 159, 152 | 155, 152 | 44, 173, 284, 342 | 79, 288, 348, 462 | 4.0 |
| High conga at 10, 50 ms | 249, 204 | 242, 207 | 142, 266, 340, 388 | 164, 240, 271, – | 2.1 |
| Rim shot | 488, 1442 (−11 dB), 2379 (−18) | 475, 1406 (−10), 2321 (−17) | 8, 12, 16, 20 | 8, 12, 16, 19 | 6.6 |
| Claves | 2278 | 2283 | 10, 12, 14, 20 | 7, 9, 11, 13 | 3.9 |
| Cow bell | 4104, 769, 4873, 3335 | the same | 50, 94, 126, 142 | 54, 101, 130, 147 | 0.9 |
| Closed hi-hat | lines at 12960, 10270, 15840 | the same | 30, 64, 84, 95 | 33, 66, 84, 95 | 3.1 |
| Open hi-hat | as the closed one | the same | 185, 234, 260, 275 | 198, 251, 281, 300 | 3.0 |
| Cymbal | 15840, 12955, 10268; 156 below | the same | 56, 152, 264, – | 96, 198, 280, 353 | 3.9 |

For the metal drums, *drawn* uses the recorded unit's oscillator pitches, so that levels can be compared band by band: the hi-hats, the cow bell and the cymbal's first 200 ms are then mostly within 2 dB of the
recording in every band above 600 Hz. A conga's times say little by themselves, as noise carries them and differs at every stroke.

The pack calls the open hi-hat "Cymbal" and the cymbal "Cymbal 2". The first one's times are the open hi-hat's circuit's, and the second one's strongest line is the cymbal's.

A drum was to pass when, against *drawn*:

- its pitch is within 1 % at each of the times above;
- each time is within 10 %, or 5 ms if that is more; under 30 ms, within 10 % or 1 ms;
- its attack, the first 10 ms by itself, is within 2 dB in level and 3 dB in each octave that is no more than 30 dB below the strongest;
- after that, each octave from 90 Hz up is within 3 dB in steps of 20 ms until it is 30 dB down. For noise and metal, both sides are averages of 16 strokes;
- its level is within 2 dB.

These say whether we have built the circuit. Whether it is a KR-55 is judged against the recording, first by the table and then blind, by ear.

### What the drawing doesn't settle

| Question | Choice | Evidence |
|---|---|---|
| Which way the switch between toms and congas works | closed, which shortens and sharpens, for congas; the drawing labels it the other way round | Only so do all four recorded drums fit, each pair with one trimmer setting. As labelled, the high tom would be 24 Hz flat at 200 ms and the high conga 80 Hz flat at the start |
| The toms' trimmers | legs of 240 and 196 Ω, of 100 to 300 | Both toms are then within 2 Hz of the recording throughout |
| White noise's level, a trimmer | 0.6 V; the congas' own trimmer is [set to the recording](#what-we-set-to-the-recording) | The snare is then within 3 dB of the recording above 2.9 kHz |
| The op-amps' speed, and how alike the claves' two filters are | 1 MHz; the second one's capacitors 5 % larger | At 2.4 kHz the claves need a gain near 1000, which such a part barely has. Tuned alike, the first filter would keep the second at its limits for twice as long as recorded. Both numbers are fitted, to one recording |
| How far an op-amp's output goes | 1.3 to 13.7 V of 15 | Usual for such parts. It sets the rim shot's level |
| C116, printed ".0081" | .0018 µF | Only that gives the 8529 Hz printed beside it |
| Metal tones | the recorded unit's for the cymbal and the hi-hats; the printed ones for the cow bell | The recorded unit's are 1 % lower to 7 % higher than printed. In a listening test the cymbal with the printed ones did not pass for the recorded one |

### What we set to the recording

In a blind test against the recording, all but the cymbal and the high conga were good enough to ship with their drawn values. Those two now follow the recorded unit where it differs from the drawing. Each value below is a fit to
that one unit, not read off the drawing:

| Value | Drawn | Ours | Fitted to |
|---|---|---|---|
| The ring's six oscillators, Hz | 272, 8529, 633, 9073, 1458, 13500 | 281.5, 8998, 661, 9610, 1439, 14398 | the lines of the cymbal. The hi-hats have the same oscillators, and the open one's eight strongest lines are then within 0.1 % of the recorded ones |
| Cymbal, high part: the capacitor that lets it fade | 0.015 µF | 0.0177 µF | five strokes from the loops and the single hit. Before, ours were 4 dB too weak above 7 kHz after 200 ms, and as drawn 1.5 |
| Cymbal, low part: the same capacitor, and its resistor into the balance knob | 0.039 µF, 15k | 0.0585 µF, 23k | the same strokes. As drawn, 300 Hz to 1.3 kHz was 7 dB too loud for the first 150 ms |
| Congas: trimmer VR10, how much of its 20 kΩ is before the low noise | not given | 12 kΩ, which lets a quarter through of what it would at 0 | the slap's level and evenness, in ten strokes of the low conga. Louder noise is bent by its transistor into spikes one way: with VR10 at 3.7 kΩ its skew is −0.6, where the recording's is −0.2 |
| Congas: the slap's transistor, gain backwards | not given; 4 elsewhere | 12 | the slap's level beside the tone |

With them the cymbal is 2.3 dB from the recording, over seventeen bands and to 450 ms, where it was 3.2. Between 290 Hz and 4.5 kHz, from 6 to 210 ms, the low conga is 1.8 dB from it and the high one 2.6, and on average within 0.4. The pack has one stroke of the high conga by itself, so the low one's ten decide the
values that the two share. The single cymbal is faded out by its editor from 350 ms on; the loops show that it rings on.

Two tests hold what level and times don't show: `the_congas_slap_is_the_recorded_ones` and `the_ring_has_the_recorded_pitches`.

Heard blind beside the recording, old against new, the new cymbal, high conga and hi-hats won and were the ones to ship; the low conga could not be told apart ([F-474](findings.md)).

## How it came out

Drum-K79 against *drawn*, by [drumk79_compare.py](../scripts/drumk79_compare.py). Times are to the same four marks as above, with *drawn* in brackets; **bold** misses its mark. *Drawn* was calculated again for this table, with 16 strokes and the plug-in's
oscillator pitches, and for the congas and the cymbal with the values set to the recording, so its times differ from the first table's.

| Drum | Level | Pitch | Times, ms | What misses |
|---|---|---|---|---|
| Bass drum | 0.0 dB | within 0.2 % | 60, 112, 164, 216 (60, 112, 164, 216) | nothing |
| Low tom | −0.2 | 0.7 % | 74, 148, 225, 306 (74, 148, 224, 303) | nothing |
| High tom | −0.1 | 0.1 % | 54, 110, 168, 226 (54, 110, 168, 226) | nothing |
| Rim shot | −0.9 | 0.1 % | 8, 13, 16, 20 (8, 13, 16, 20) | nothing |
| Claves | −0.2 | 0.1 % | 9, 11, 12, **17** (9, 11, 13, 20) | the last time, by 3 ms. The first 11 ms are within 0.3 dB; what comes after is 30 dB down |
| Low conga | 0.0 | 0.8 % | 80, 188, 300, 364 (76, 176, 300, 360) | nothing |
| High conga | +0.1 | **1.2 %** at 50 ms | **80**, 236, 318, 378 (94, 226, 324, 378) | by chance: other draws of 16 strokes move the drawn first time between 67 and 106 ms and its pitch by 3 %. With the same noise on both sides every octave from 90 Hz to 11 kHz is within 0.4 dB (compared once; no script is kept) |
| Snare drum | +0.6 | 0.1 % | 42, 81, 102, 122 (38, 78, 102, 120) | nothing. With the same noise on both sides, octaves up to 11 kHz are within 0.4 dB, and the one above 0.5 |
| Cow bell | +0.3 | as printed | 48, 94, 123, **158** (50, 96, 126, 142) | the end fades slower, 40 dB down |
| Closed hi-hat | +0.4 | as recorded | 31, 64, 82, **108** (30, 64, 84, 95) | the last time, 40 dB down |
| Open hi-hat | −0.1 | as recorded | 186, 235, 260, 290 (185, 234, 260, 275) | nothing |
| Cymbal | −0.1 | as recorded | **87**, 198, 278, **569** (60, 180, 283, 499) | the first and the last time. The recorded unit takes 96, 198 and 280 ms to the first three |

Octave by octave, every other band is within 3 dB until it is 30 dB down; both hi-hats are within 1.1 dB. In the plug-in they play 0.8 (closed) and 1.2 LU (open) softer than that, so that rhythms made with 0.4.0 or before keep their balance.

The hi-hats' reference has to be fine: our own solver at 1 µs has them 3 dB too quiet above 6 kHz in the first 10 ms, and comes within 0.3 dB of ngspice only at 1/16 µs. For the cymbal's first 10 ms 1 µs is enough, within 0.3 dB of ngspice above 2.9 kHz.

The rest was tested in the plug-in:

- **A second stroke** 130 ms after the first, while that still rings: the bass drum's and the low tom's extremes are within 4 % of *drawn*.
- **A roll** by keys, faster than the original can step, down to 20 ms from stroke to stroke: every stroke is heard. The line that strikes a drum is then taken to have been back up for half the time.
- **The closed hi-hat** stops the open one; a balance knob changes how loud its neighbours are, as *drawn*.
- **44.1, 48 and 96 kHz** give the same level within 0.3 dB, and times within 5 ms, but for the cymbal's last, which is 7 ms later at 44.1 kHz than at 48.
- **What folds back:** nothing between the cow bell's lines is louder than −58 dB of its strongest. The hi-hats' and the cymbal's lines are too close together for that; each third of an octave is within 2.4 dB of the same drum at eight times the rate,
  down to 30 dB below the strongest.
- **Cost** at 48 kHz, of one core of an M5 Pro: 3.2 % for a rhythm and 9.6 % for all ten drums on every step. The snare drum is the dearest, 3.4 %.
- **The solver** leaves no sample unsolved, at three rates, at the ends of the knobs and down to 3 ms between strokes, and forgets a microvolt of extra noise.

### What we fitted

These are not read off the drawing, over and above [those it doesn't settle](#what-the-drawing-doesnt-settle). They stand for what the plug-in's circuit leaves out, and were set so that it agrees with *drawn*:

| Value | Where | Stands for |
|---|---|---|
| 230, 14, 12.6 and 15 pF; 12 and 155 µs | base of the lower transistor: hi-hats; cymbal, low and high part; cow bell | how far that base sinks while the upper transistor is shut, and how soon it is back |
| 9 and 5 µs | cymbal, cow bell | how slowly the pair of transistors follows; without it the top octave is too loud. The hi-hats need none |
| 0.235 µF for the drawn 0.22 | the open hi-hat's capacitor | its latch and diode |

## Balance

All six channels meet at one capacitor before the mixer's amplifier, so each knob also changes how much bass the others keep. When the cymbal's knob is turned down, the bass drum's first swing loses about 2 dB and what follows about 4, so its attack sounds higher.
Drum-K79 keeps that.

The hits don't say how loud a drum is beside another, but drums struck together do. Snare, rim shot, low tom and claves stand to each other as the drawing says, within 3 dB, with all knobs full. Hi-hats, cow bell and
cymbal are 2 to 17 dB quieter in the recording than drawn; the hi-hats and the cymbal have knobs of their own, so their owner may have turned them down. Drum-K79 opens with the cymbal's knob 10 dB down and the hi-hats' 4 dB. The cow bell, about 6 dB down there, shares
its knob with rim shot and claves, so it stays as drawn; its LEVEL turns it down.

## Rhythm

Measured on loops of all 48 rhythms at three tempos and three swing settings, by the times between strokes only, and read from the drawing and the manual.

| | The original | Drum-K79 |
|---|---|---|
| Step | a sixteenth: four to a beat. Two bars of 16 steps; waltzes 12; 5/4 has one bar of 20 | the same |
| Ballads | 12 steps to a bar, three to a beat. A second capacitor slows the clock so that the beat stays about where it was: steps are 1.27 to 1.30 times as long, where the printed values would give 1.47 | three to a beat, 4/3 as long, so that it fits a song |
| Swing | the clock's limit goes up for two steps and down for two, so the first eighth of a beat is longer. Measured 1.35 and 2.59 to 1; the parts allow 1 to about 6 | the first half of the steps of each beat get longer, up to 6 to 1; in sixteenths those are the same steps. The beat itself stays, as measured within 1.5 %. Where a beat has three steps, nothing swings: by the drawing the original lengthens two steps of four there too, which would move the beats against a song |
| SWING ONLY / ALL RHYTHMS | whether other groups than Swing follow the knob | the same |
| Intro/fill in, stopped | starts with a bar of intro, then the rhythm from its first bar | the intro waits for START. If the button started it, START/STOP would be out while the rhythm runs, and the host would save that |
| Intro/fill in, playing | the fill takes over at once and lasts to the end of the bar; in the last two beats of bar 2 it is the intro's last two beats. The rhythm then starts again with bar 1 | the same by its own clock. In a song, the bar that follows is the song's |
| 5/4 | intro and fill are the same pattern | the same |
| Two groups at once | with a waltz or a ballad, another rhythm loses beat 3 of each bar and goes in three; with 5/4 it is bar 1 and the first beat of bar 2 | TIME, a switch on the lid: OWN, 3/4, 12/8, 5/4 |
| Tempo | 38 to 380 beats a minute by the parts | 40 to 300, or the song's |
| Stop | ends the open hi-hat. Some 0.12 s later a switch shorts the mixer's amplifier, so nothing rings on | the same for what the rhythm struck; what keys struck rings out |
| Open hi-hat struck twice | the second does nothing until a closed one has come between | it starts again |
| Open and closed on one step | the closed one stops it | the same |

In a song, bar and step come from the song's position, as in Drum-R80, so loops and jumps stay in the pattern. AUTO FILL, which the original lacks, plays the fill in every 2nd, 4th, 8th or 16th bar.

The groups are Waltz, Ballad, Five, Pop, Rock, Hard Rock, Disco, Funk, Machine, Motorik, Swing, Reggae, Bossa, Samba, Ballroom and March: styles anyone may play, not Korg's list. They were written without looking at Korg's
rhythm charts, and no dump of the ROM was used. Machine is for the early synthesiser pop that made these boxes known, and the patch Plastic Raincoat goes with it: short hi-hats, a dry snare, a lower bass drum.

## Outside its reach

Parts differ from unit to unit and drift as they warm up; Drum-K79 is one unit at one temperature. The sources are Korg's service drawings (KLM-198 and the sound board), the owner's manual,
[Electric Druid's description](https://electricdruid.net/analogue-drums-korg-kr-55/) of the circuits, whose drawings and code are not used, and *Korg KR-55* by Symbion Project, a pack of recordings.
