# Drum-R80: a drum machine made of circuits

How Drum-R80 makes its sixteen sounds and keeps its pattern on the song. Built on 29 December 2026; how to use it is in the
[manual](../plugins/drumr80/README.md), and sources are in the [findings](findings.md#drum-r80-based-on-the-roland-tr-808). Diagram:
[drum-machine-flow.html](drum-machine-flow.html); select a box for what the original does there and what Drum-R80 does.

## Two kinds of circuit

- **A filter that rings when it is struck.** An op-amp with a bridged T in its feedback: two capacitors, a resistor across them and one to ground. A 1 ms pulse sets it off, and the parts
  fix its pitch and how long it lasts. Bass drum, snare drum, toms, congas, rim shot and claves are these.
- **An envelope that a sound chops up.** A capacitor is charged by the pulse and runs empty, and one transistor connects it through or not, as fast as the sound at its base says. The
  sound decides the timbre and the envelope the loudness. Hi-hats, cymbal, cow bell, maracas and the snare drum's wires are these.

The snare drum's circuit can be [looked at while it sounds](drumr80-snare-schematic.html): download the page and open it in a browser. It is drawn from the code ([how](schematics.md)).

The metal sounds start from the same six square waves, which never stop, so no two strokes are the same.

Each circuit is worked out from the service notes' parts list, as volts and currents, in [steps much shorter than the host's samples](#steps). So accents, a second stroke while the first still rings, and the knobs act on
it as they do on the parts.

Every transistor that chops or amplifies, and its diodes, is solved with the rest of the drum's circuit ([how](circuit-solver.md)). Transistors that only follow a voltage are taken as perfect. The hand clap has two more shortcuts: its comparators are a table of times, and the diodes before two capacitors lose a fixed voltage.

Each circuit is a [list of parts](../circuits/README.md) in `circuits/drumr80`, which the article's drawings have too. For bass drum, cow bell, cymbal and hi-hats the plug-in plays sums made from that list, about four times as fast as solving the list itself. A test fails if they no longer fit the parts; `scripts/written.py drumr80` makes them anew.

## Steps

A calculated circuit comes closer to the real one the shorter its steps are. Drum-R80 and Drum-K79 both choose them by what the time allows (`Stepped`, in `crates/synth-dsp`):

| | Steps to a sample at 44.1 or 48 kHz | At 88.2 or 96 kHz | At 176.4 or 192 kHz |
|---|---|---|---|
| Live | 2 | 2 | 2 |
| Live, QUALITY at FINE | 4 | 2 | 2 |
| While the host renders ahead of time, as for a bounce | 8 | 4 | 2 |

- **The reported delay stays the same.** The filter that leads down to the host's rate is as long in time and as bright whatever the steps. With the longest steps a stroke itself comes 0.2 to 0.6 of a sample earlier than in a bounce.
- **The noise is the same,** drawn at 88.2 or 96 kHz and held between: finer steps change what the circuits do with it.
- **What rings when the steps change is cut short:** it fades with a time constant of 5 ms. Each step size has a kit of its own, and carrying the charges from one to the other would gain nothing: a host changes them before a bounce starts.
- **Live never waits for a kit to be made.** That takes up to 60 ms, so the two for live playing are made at the start and the finest one when the first bounce begins.

[What it changes](findings.md#drum-r80-based-on-the-roland-tr-808): F-630.

## Decisions

| Question | Choice | Why |
|---|---|---|
| How hard is a stroke? | the trigger's voltage: 4.4 V for a plain step, up to 14.4 V for an accent | That is what ACCENT sets in the original. Bass drum, toms and metal change in tone with it, not only in level |
| What is velocity 64? | a plain step | Kits and pads send most strokes above it, so they reach the accents. Below it the original has nothing, so the plain sound is turned down |
| When does a step sound? | on the sample the song's position asks for, worked out from the position | Loops, jumps and tempo changes need no memory of what came before |
| Which bar is a fill? | counted from the song's start | The same bar has the fill wherever playback begins |
| How is a pattern stored? | a number for each row, a bit for each step | 36 parameters instead of 576, saved and undone by the host; a script reads and writes it as `x...x...` |
| What about separate outputs? | eleven more stereo outputs, used when OUTPUTS is on APART | A host with one output works as before. The plug-in library read past its list of outputs and went silent when a host left some out; both are [patched](../vendor/README.md) |
| How loud is it? | 8 dB of gain after the mixer | A drum's peaks are far above its loudness, and without the gain a kit was about 15 dB quieter than the other synths' patches |

## Against the service notes

The notes list what a typical unit gives at each output, read off a scope: the time until a sound is a tenth as loud, and volts from peak to peak on a plain step. Ours are with
LEVEL up and the other knobs in the middle. For cow bell, cymbal and hi-hats they are the middle of nine strokes, as no two are alike: one of the cymbal's takes 284 to 480 ms (`figures` in `plugins/drumr80/src/voice/tests.rs`).

| Sound | Time to a tenth, ms: notes | Ours | Volts: notes | Ours |
|---|---|---|---|---|
| Bass drum | 300 (50 to 800 with DECAY) | 318 (41 to 1189) | 3.5 | 4.1 |
| Snare drum | 60 | 73 | 3 | 2.8 |
| Low, mid, hi tom | 200, 130, 100 | 187, 125, 97 | 3.5, 3, 3.5 | 4.9, 4.6, 5.0 |
| Low, mid, hi conga | 180, 100, 80 | 213, 103, 103 | 3.5, 3, 3.5 | 3.7, 2.4, 3.8 |
| Rim shot | 10 | 9 | 3 | 2.6 |
| Claves | 25 | 23 | 2.5 | 2.8 |
| Hand clap | 100 | 103 | 6 | 5.3 |
| Maracas | 25 to 35 | 22 | 3 | 3.8 |
| Cow bell | 50 | 108 | 3.5 | 3.8 |
| Cymbal | 800 (350 to 1200) | 424 (237 to 588) | 3.5 | 3.9 |
| Open hi-hat | 450 (90 to 600) | 400 (87 to 536) | 3.5 | 3.8 |
| Closed hi-hat | 50 | 41 | 3 | 2.8 |

The cow bell is furthest off; a recorded unit's takes 122 ms, near ours. These times end where the wave's peaks last reach a tenth, as on a scope; [recordings.md](recordings.md#drum-r80-and-the-tr-808) goes by the energy in 20 ms, by which our cow bell takes 152 ms. It falls fast and then slowly, so a small difference in how loud the start is moves the point where a tenth is reached a long way.
Pitches are within 4 % of what the parts give: 49 to 52 Hz for the bass drum, for which the notes' table has 56.

Two resistors aren't as printed, because with those a recorded unit's drums would sound otherwise: R170 in the bass drum (F-892) and R313 in the claves (F-893). [What else is set by us](findings.md#drum-r80-based-on-the-roland-tr-808): F-891.

## Measured

- **Folding:** the six oscillators' strongest line that comes back from above the sample rate is 66 dB below their loudest; the cow bell's is 101 dB below. Hi-hats and
  cymbal are within 3 dB, in each third of an octave down to 30 dB below the strongest, of what they are at eight times the rate.
- **CPU:** about 4.3 % of one core of an M5 Pro for a beat of bass drum, snare drum and hi-hats, about 17 % with every sound on every step at 48 kHz, 0.2 % when nothing sounds (F-897). The cymbal is the dearest sound, then the open hi-hat.
- **Loudness:** kits play between −24.2 and −19.1 LUFS, with true peaks up to −0.5 dBTP ([all patches](levels.md)).

## Not covered

Only its snare drum and closed hi-hat have been listened to, blind and beside recordings; it has not been opened in Logic. [Recordings of three units](recordings.md#drum-r80-and-the-tr-808) show the end of its hand clap quieter than theirs. Our circuits leave out how parts differ from unit to unit, and how they warm up.
