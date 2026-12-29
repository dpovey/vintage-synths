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
  claves are driven far past the limits.
- **Two transistors on top of each other** (cymbal, both hi-hats, cow bell). The upper one is switched by metal tones and the lower one lets through what an envelope says.
- **A transistor used as a resistor** (the snare's wires, the congas' slap). An envelope at its base decides how much noise reaches the mixer.

The metal tones come from eight square-wave oscillators, paired by exclusive-or gates. In the upper transistor they turn into on and off again, at moments that depend on a charge which
drifts between edges. Those moments are calculated exactly rather than sample by sample, and each edge is then rounded, so that little folds back below half the sample rate.

## Targets

*Drawn* is a calculation of the circuit as printed, by a solver that shares no code with the plug-in ([drum79_circuits.py](../scripts/drum79_circuits.py), 1 µs steps, transistors and diodes by
their equations). *Recorded* is one unit from 2019, bought single hits that are not in this repository; each is scaled to its own peak. Times are from the start until the energy in 5 ms was last above
−10, −20, −30 and −40 dB of its highest.

| Drum | Pitch: drawn | Recorded | Times, ms: drawn | Recorded | Volts at the mixer, drawn |
|---|---|---|---|---|---|
| Bass drum | 57.9 Hz, third harmonic −21 dB | 57.5, −20 | 54, 112, 164, 216 | 59, 103, 138, 165 | 3.4 |
| Snare | 259 falling to 253 | 247 to 234 | 38, 78, 102, 122 | 35, 72, 104, 124 | 4.8 |
| Low tom | 140 to 136 | 146 to 134 | 64, 136, 214, 292 | 80, 158, 236, 318 | 3.6 |
| High tom | 204 to 188 | 198 to 189 | 40, 84, 136, 192 | 57, 117, 180, 254 | 1.8 |
| Low conga | 129 | 156 to 135 | 80, 192, 284, 348 | 77, 289, 347, 462 | 3.5 |
| High conga | 159 to 155 | 247, then hidden by noise | 78, 204, 314, 370 | 164, 240, 271, – | 2.8 |
| Rim shot | 488, 1443 (−11), 2379 (−18) | 476, 1405 (−10), 2320 (−18) | 8, 12, 16, 20 | 8, 13, 16, 20 | 6.6 |
| Claves | 2396 | 2283 | 8, 10, 14, 24 | 7, 9, 11, 12 | 3.9 |
| Cow bell | 4105, 769, 3335, 4874 | the same | 64, 108, 138, 156 | 54, 101, 130, 146 | 0.9 |
| Closed hi-hat | lines at 12960, 15840, 10270 | the same | 46, 73, 88, 98 | 33, 66, 84, 95 | 2.1 |
| Open hi-hat | as the closed one | the same | 198, 240, 264, 276 | 202, 253, 282, 300 | 2.6 |
| Cymbal | as the hi-hats, 156 Hz below | the same | 56, 162, 326, – | 98, 301, 406, 439 | 3.9 |

For the metal drums, *drawn* uses the recorded unit's oscillator pitches, so that levels can be compared band by band: the closed and open hi-hats, the cow bell and the cymbal's first 200 ms are then
mostly within 2 dB of the recording in every band above 600 Hz.

A drum passes when the plug-in is, against *drawn*:

- within 1 % in pitch, and within 10 % or 5 ms in each time;
- within 3 dB in each band from 90 Hz up, 20 ms at a time, until it is 30 dB down. Ringing tone, first 10 ms and noise are compared apart, because an average over all of it can hide a wrong attack;
- within 2 dB in level.

Against the recording, it may miss by no more than *drawn* does, plus the same margins. The table shows where the drawing and that unit part.

### What the drawing alone doesn't settle

| Question | Choice | Evidence |
|---|---|---|
| White noise's level, set by a trimmer | 0.6 V | The snare is then within 3 dB of the recording in most bands and steps of 20 ms. The congas' low noise is 0.3 V by the same comparison |
| The toms' trimmers (100 to 300 Ω in the leg) | 300 Ω | Both recorded toms are then within 5 Hz |
| The claves' two filters | first one's capacitors 5 % smaller | Tuned alike, the first keeps the second at its limits for 8 ms. The recording leaves them after 4 ms, as it does when two filters with 5 % parts differ |
| The op-amps' speed | 1 MHz | At 2.4 kHz the claves need a gain near 1000, which such a part barely has. That takes the pitch from 2444 to 2306 Hz; 2283 is recorded |
| C116, printed ".0081" | .0018 µF | Only that gives the 8529 Hz printed beside it |
| Metal tones | the frequencies printed in the drawing | The recorded unit's are 1 % lower to 7 % higher. That is one unit's spread |

### Known misses of the drawing

- The recorded high tom takes a third longer. It would fit if the switch bridged the 1 MΩ resistor instead of the 2.2 MΩ one; the drawing is clear, so the drawn one stays, and DECAY reaches the other.
- The recorded high conga starts with 247 Hz for 50 ms. Nothing in the drawing gives that.

## Balance

The hits don't say how loud a drum is beside another, but drums struck together do. Snare, rim shot, low tom and claves stand to each other as the drawing says, within 3 dB, with all knobs full. Hi-hats, cow bell and
cymbal are 2 to 17 dB quieter in the recording than drawn; the hi-hats and the cymbal have knobs of their own, so their owner may have turned them down. The drawn levels stay, and the balance knobs of the first
patch start at the recorded balance.

## Rhythm

Measured on loops of all 48 rhythms at three tempos and three swing settings, by the times between strokes only, and read from the drawing and the manual.

| | The original | Drum-79 |
|---|---|---|
| Step | a sixteenth: four to a beat. Two bars of 16 steps; waltzes 12; 5/4 has one bar of 20 | the same |
| Ballads | 12 steps to a bar, three to a beat. A second capacitor slows the clock so that the beat stays about where it was: steps are 1.28 times as long | three to a beat, exactly 4/3 as long, so that it fits a song |
| Swing | the clock's limit goes up for two steps and down for two, so the first eighth of a beat is longer. Measured 1.35 and 2.59 to 1; the parts allow 1 to 6.5 | the same steps move. The beat itself stays, as measured within 1.5 % |
| SWING ONLY / ALL RHYTHMS | whether other groups than Swing follow the knob | the same |
| Intro/fill in, stopped | starts with a bar of intro, then the rhythm from its first bar | the same |
| Intro/fill in, playing | the fill takes over at once and lasts to the end of the bar; in the last two beats of bar 2 it is the intro's last two beats | the same |
| 5/4 | intro and fill are the same pattern | the same |
| Two groups at once | a waltz or 5/4 button with another turns that into 3 or 5 beats | a switch beside the buttons: OWN, 3/4, 5/4 |
| Tempo | 38 to 380 beats a minute by the parts | 40 to 300, or the song's |

In a song, bar and step come from the song's position, as in Drum-80, so loops and jumps stay in the pattern. AUTO FILL, which the original lacks, plays the fill in every 2nd, 4th, 8th or 16th bar.

The groups are Waltz, Ballad, Five, Pop, Rock, Hard Rock, Disco, Funk, Machine, Motorik, Swing, Reggae, Bossa, Samba, Ballroom and March: styles anyone may play, not Korg's list. Machine is for the early
synthesiser pop that made these boxes known, and a patch of the same kind goes with it: short hi-hats, a dry snare, a lower bass drum.

## Outside its reach

Parts differ from unit to unit and drift as they warm up; Drum-79 is one unit at one temperature. The sources are Korg's service drawings (KLM-198 and the sound board), the owner's manual,
[Electric Druid's description](https://electricdruid.net/analogue-drums-korg-kr-55/) of the circuits, whose drawings and code are not used, and *Korg KR-55* by Symbion Project, a pack of recordings.
