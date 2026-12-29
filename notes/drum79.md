# Drum-79: the Korg KR-55's circuits, with rhythms of our own

How Drum-79 is to make its drums and keep its rhythms, and what each drum is measured against. It is based on the Korg KR-55 (1979): analogue circuits
played by 48 preset rhythms, with an intro and a fill for each group. Diagram: [drum79-flow.html](drum79-flow.html); select a box for what the original does there
and what Drum-79 does.

## Decisions

| Question | Choice | Why |
|---|---|---|
| How is a drum made? | from its circuit, with the values printed in Korg's drawings; no samples | A calculation of the drawn circuits already agrees with a recorded unit ([below](#targets)) |
| Whose rhythms? | our own: 16 groups with A, B and C, an intro and a fill each | Korg's are in a ROM. They are neither copied nor transcribed |
| How does a rhythm run? | like the original: steps, swing, intro and fill work as [described below](#rhythm) | That is much of how it plays |
| Can users write patterns? | yes, with Drum-80's steps: A, B and a fill of up to 16 steps | The original can't; it is a switch, apart from the original's controls |
| What does the original's front keep? | six balance knobs, volume, tempo, swing with its switch, 16 rhythm buttons, A/B/C, start/stop, intro/fill in | All it has. A group of drums shares a knob, as there |
| What is added, and where? | tune, decay and level for each drum, velocity, own steps, separate outputs: on a strip of their own | The original can be played without looking there. In the middle, each added knob leaves the drawn value |
| Does velocity count? | only with its switch on | The original strikes every drum equally hard. With the switch on, 64 is as loud as a step |
| What is shared with Drum-80? | the step editor, the clock and the mixer's limiter | `rhythm` gains swing, an intro and a fill that starts at once. Drum-80 must sound the same to the bit |

## Three kinds of circuit

- **A filter that rings when it is struck** (bass drum, snare's body, toms, congas, rim shot, claves, the cymbal's low part). An op-amp with a bridged T in its feedback. All seven are one
  piece of code with two capacitors as its state: the output is `plus + a - b`, held between the supply's limits, and the middle of the T is `output + b`. Holding it matters: rim shot and
  claves are driven far past the limits. The op-amp's speed is a third state; its effect on pitch and decay is worked out beforehand and put into the parts' values.
- **Two transistors on top of each other** (cymbal, both hi-hats, cow bell). The upper one is switched by metal tones and the lower one lets through what an envelope says.
- **A transistor used as a resistor** (the snare's wires, the congas' slap). An envelope at its base decides how much noise reaches the mixer.

The metal tones come from eight square-wave oscillators, paired by exclusive-or gates. In the upper transistor they turn into on and off again, at moments that depend on a charge which
drifts between edges. Those moments are calculated exactly rather than sample by sample, and each edge is then rounded, so that little folds back below half the sample rate.

## Targets

*Drawn* is a calculation of the circuit as printed, all knobs full, by a solver that shares no code with the plug-in ([drum79_circuits.py](../scripts/drum79_circuits.py), 1 µs steps, transistors and
diodes by their equations). *Recorded* is one unit from 2019: bought single hits that are not in this repository, each scaled to its own peak. Times are from the start until the energy in
5 ms was last above −10, −20, −30 and −40 dB of its highest, without what lies below 90 Hz except for the bass drum.

| Drum | Pitch, Hz: drawn | Recorded | Times, ms: drawn | Recorded | Volts, drawn |
|---|---|---|---|---|---|
| Bass drum at 10, 50, 100 ms | 72.6, 58.6, 57.9 | 67.0, 58.1, 57.4 | 58, 110, 162, 214 | 59, 103, 138, (fades out) | 2.9 |
| Snare at 10, 50, 100 ms | 253, 256, 247 | 241, 243, 237 | 38, 82, 102, 122 | 35, 73, 107, 124 | 4.5 |
| Low tom at 10, 50, 100, 200 ms | 151, 146, 143, 135 | 151, 145, 143, 135 | 74, 148, 224, 302 | 80, 158, 237, 319 | 3.6 |
| High tom, same times | 198, 195, 192, 188 | 199, 197, 193, 189 | 56, 112, 170, 228 | 58, 119, 181, 254 | 1.8 |
| Low conga at 10, 50 ms | 159, 152 | 155, 152 | 44, 173, 284, 342 | 79, 288, 348, 462 | 3.8 |
| High conga at 10, 50 ms | 250, 205 | 242, 207 | 142, 266, 328, 390 | 164, 240, 271, – | 2.0 |
| Rim shot | 488, 1442 (−11 dB), 2379 (−18) | 475, 1406 (−10), 2321 (−17) | 8, 12, 16, 20 | 8, 12, 16, 19 | 6.6 |
| Claves | 2278 | 2283 | 10, 12, 14, 20 | 7, 9, 11, 13 | 3.9 |
| Cow bell | 4105, 769, 4874, 3335 | the same | 64, 108, 138, 156 | 54, 101, 130, 147 | 0.9 |
| Closed hi-hat | lines at 12960, 10270, 15840 | the same | 44, 72, 88, 98 | 33, 66, 84, 95 | 2.2 |
| Open hi-hat | as the closed one | the same | 194, 238, 262, 274 | 198, 251, 281, 300 | 2.6 |
| Cymbal | 15840, 12955, 10268; 156 below | the same | 56, 152, 354, – | 96, 198, 280, 353 | 3.9 |

For the metal drums, *drawn* uses the recorded unit's oscillator pitches, so that levels can be compared band by band: the hi-hats, the cow bell and the cymbal's first 200 ms are then mostly within 2 dB of the
recording in every band above 600 Hz. A conga's times say little by themselves, as noise carries them and differs at every stroke.

The pack calls the open hi-hat "Cymbal" and the cymbal "Cymbal 2". The first one's times are the open hi-hat's circuit's, and the second one's strongest line is the cymbal's.

A drum passes when, against *drawn*:

- its pitch is within 1 % at each of the times above;
- each time is within 10 %, or 5 ms if that is more; under 30 ms, within 10 % or 1 ms;
- its attack, the first 10 ms by itself, is within 2 dB in level and 3 dB in each octave that is no more than 30 dB below the strongest;
- after that, each octave from 90 Hz up is within 3 dB in steps of 20 ms until it is 30 dB down. For noise and metal, both sides are averages of 16 strokes;
- its level is within 2 dB.

Four more things are tested that a single stroke can't show: a second stroke while the first still rings, the closed hi-hat stopping the open one, balance knobs changing each other's drums, and the same sound at 44.1, 48 and 96 kHz.
These say whether we have built the circuit. Whether it is a KR-55 is judged against the recording, first by the table and then blind, by ear.

### What the drawing doesn't settle

| Question | Choice | Evidence |
|---|---|---|
| Which way the switch between toms and congas works | closed, which shortens and sharpens, for congas; the drawing labels it the other way round | Only so do all four recorded drums fit, each pair with one trimmer setting. As labelled, the high tom would be 24 Hz flat at 200 ms and the high conga 80 Hz flat at the start |
| The toms' trimmers | legs of 240 and 196 Ω, of 100 to 300 | Both toms are then within 2 Hz of the recording throughout |
| White noise's level, a trimmer | 0.6 V; the congas' low noise 0.3 V | The snare is then within 3 dB of the recording above 2.9 kHz |
| The op-amps' speed, and how alike the claves' two filters are | 1 MHz; the second one's capacitors 5 % larger | At 2.4 kHz the claves need a gain near 1000, which such a part barely has. Tuned alike, the first filter would keep the second at its limits for twice as long as recorded. Both numbers are fitted, to one recording |
| How far an op-amp's output goes | 1.3 to 13.7 V of 15 | Usual for such parts. It sets the rim shot's level |
| C116, printed ".0081" | .0018 µF | Only that gives the 8529 Hz printed beside it |
| Metal tones | the frequencies printed in the drawing | The recorded unit's are 1 % lower to 7 % higher |

The recorded cymbal is louder than *drawn* between 50 and 100 ms: it takes 96 ms to fall by 10 dB, not 56. We found no reason for that.

## Balance

All six channels meet at one capacitor before the mixer's amplifier, so each knob also changes how much bass the others keep. The bass drum loses about 1 dB, and its attack sounds higher, when the cymbal's knob is turned down.
Drum-79 keeps that.

The hits don't say how loud a drum is beside another, but drums struck together do. Snare, rim shot, low tom and claves stand to each other as the drawing says, within 3 dB, with all knobs full. Hi-hats, cow bell and
cymbal are 2 to 17 dB quieter in the recording than drawn; the hi-hats and the cymbal have knobs of their own, so their owner may have turned them down. The first patch starts at the recorded balance.

## Rhythm

Measured on loops of all 48 rhythms at three tempos and three swing settings, by the times between strokes only, and read from the drawing and the manual.

| | The original | Drum-79 |
|---|---|---|
| Step | a sixteenth: four to a beat. Two bars of 16 steps; waltzes 12; 5/4 has one bar of 20 | the same |
| Ballads | 12 steps to a bar, three to a beat. A second capacitor slows the clock so that the beat stays about where it was: steps are 1.27 to 1.30 times as long, where the printed values would give 1.47 | three to a beat, 4/3 as long, so that it fits a song |
| Swing | the clock's limit goes up for two steps and down for two, so the first eighth of a beat is longer. Measured 1.35 and 2.59 to 1; the parts allow 1 to about 6 | the same steps move, up to 6 to 1. The beat itself stays, as measured within 1.5 % |
| SWING ONLY / ALL RHYTHMS | whether other groups than Swing follow the knob | the same |
| Intro/fill in, stopped | starts with a bar of intro, then the rhythm from its first bar | the same |
| Intro/fill in, playing | the fill takes over at once and lasts to the end of the bar; in the last two beats of bar 2 it is the intro's last two beats. The rhythm then starts again with bar 1 | the same by its own clock. In a song, the bar that follows is the song's |
| 5/4 | intro and fill are the same pattern | the same |
| Two groups at once | with a waltz or a ballad, another rhythm loses beat 3 of each bar and goes in three; with 5/4 it is bar 1 and the first beat of bar 2 | a switch beside the buttons: OWN, 3/4, 12/8, 5/4 |
| Tempo | 38 to 380 beats a minute by the parts | 40 to 300, or the song's |
| Stop | ends the open hi-hat | the same; the other drums ring out |

In a song, bar and step come from the song's position, as in Drum-80, so loops and jumps stay in the pattern. AUTO FILL, which the original lacks, plays the fill in every 2nd, 4th, 8th or 16th bar.

The groups are Waltz, Ballad, Five, Pop, Rock, Hard Rock, Disco, Funk, Machine, Motorik, Swing, Reggae, Bossa, Samba, Ballroom and March: styles anyone may play, not Korg's list. They were written without looking at Korg's
rhythm charts, and no dump of the ROM was used. Machine is for the early synthesiser pop that made these boxes known, and a patch of the same kind goes with it: short hi-hats, a dry snare, a lower bass drum.

## Outside its reach

Parts differ from unit to unit and drift as they warm up; Drum-79 is one unit at one temperature. The sources are Korg's service drawings (KLM-198 and the sound board), the owner's manual,
[Electric Druid's description](https://electricdruid.net/analogue-drums-korg-kr-55/) of the circuits, whose drawings and code are not used, and *Korg KR-55* by Symbion Project, a pack of recordings.
