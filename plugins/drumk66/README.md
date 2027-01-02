# Drum-K66

A drum machine with fifteen voices and twenty rhythms, based on the Korg Mini Pops 7 of 1966. Every voice plays from the original's circuit, calculated part by part.
**The rhythms are our own,** in the styles that its keys name, and not copied from Korg's drawing. **How long its coils ring is fitted to a recording of one unit,** because Korg's drawing doesn't say what they lose.

![A silver-green plate between wooden cheeks: five sliders with blue and yellow caps, a large tempo knob and two switches, two rows of rhythms' names over ten white keys, and behind it a brown board with eleven blue trimmers](../../demo/drumk66.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/drumk66/), or [hear every patch](../../demo/drumk66-presets.m4a). Bindings, effects and scripts work [the same in every synth](../../docs/using.md).

## Play a rhythm

1. Push one of the ten white keys, then START. Each key has two names above it: ROW chooses whether the upper black one or the lower gold one counts, and the green or the red lamp shows which.
2. TEMPO sets the speed, unless the song plays: then the rhythm goes by the song's tempo and position.
3. PUSHED TOGETHER WITH adds a second key's rhythm to the first. On the original you push two keys at once.

Another rhythm begins with the next measure.

| Control | What it does |
|---|---|
| QUIJADA, GUIRO, TAMBOURINE | how loud these three are, in any rhythm that has them. A quijada is a donkey's jawbone, whose teeth rattle; a guiro is a gourd with notches that a stick scrapes |
| VOLUME | of everything. Near the top, many voices struck together are rounded off |
| BALANCE | down: more bass drum, and softer hi-hat and cymbals; up: the other way round, by about 4 dB each. The other voices stay |
| TEMPO | 34 to 410 beats a minute |
| START BY | SONG: it also runs whenever the song plays |
| QUALITY | FINE calculates the circuits in finer steps, for up to twice the processor time. In the densest playing by hand the weakest sounds then end early. A bounce always uses the finest, and lets all ring |

## The trimmers behind it

The original has eleven small screws inside, set once in the factory. Ours are on the board behind the plate. Korg's drawing doesn't say how they stood, so ours start in the middle, and PREAMP low. GUIRO SPEED starts where the drawing's 65 scrapes a second are.

| Trimmer | What it does |
|---|---|
| CYMBAL 1, CYMBAL 2, HI-HAT, SNARE 1, SNARE 2, TAMBOURINE | how loud each voice is, and for some how long |
| NOISE | how loud the hiss is that these six are made from. Up, they get rougher |
| QUIJADA SPEED, GUIRO SPEED | how fast the teeth rattle, and how close the notches are |
| QUIJADA TONE | how loud and sharp the rattle is |
| PREAMP | how hard the voices push the last amplifier. Far up, it distorts |

## Play it from keys and pads

The notes are General MIDI's. The names along the bottom of the panel play the voices too.

| Notes (C1 is 36) | Voice |
|---|---|
| 35, **36** | Bass drum |
| **38**, **40** | Snare 1 and snare 2 |
| **37** | Rim shot |
| **42**, 44, 46 | Hi-hat; the original has only one |
| **49**, 52, 55, 57 | Cymbal 1, the longer one |
| **51**, 53, 59 | Cymbal 2 |
| **56** | Cow bell |
| 62, 63, **64** | Conga |
| **60**, **61** | Small and large bongo |
| **75** | Claves |
| **58** | Quijada |
| **74**, 73 | Guiro, long and short |
| **54** | Tambourine |

- **Velocity:** from 90 up it plays like the rhythm. Below 90 it gets quieter, which the original can't do.
- **Quijada, guiro and tambourine** are silent while their sliders are down.
- **The guiro** scrapes for eleven or five of the rhythm's clocks, of which a beat has twelve, so it follows the tempo.
- **C0 (24)** runs the rhythm while you hold it.

## Launchkey 61

Faders 1 to 5 are QUIJADA, GUIRO, TAMBOURINE, VOLUME and BALANCE. The knobs are TEMPO and the trimmers from CYMBAL 1 to NOISE. The sixteen pads play notes 36 to 51.
The MK2's PLAY and STOP turn START on and off; REWIND and FAST FORWARD load the patch before and the next.

## What differs from the original

- **Rhythms** are ours, as above.
- **How long it rings** is set by the losses of its coils, which Korg's drawing leaves out. Bass drum, small bongo and snares are fitted to a recording of one unit; the other coils share one middling loss, which leaves the conga a fifth too short and the cow bell a third too long.
- **The rim shot misses the pitch that Korg printed,** because the parts that Korg printed do: it rings at 1.55 kHz and not 860 Hz, as the recorded unit does.
- **The quijada's oscillator stops** once no quijada can be heard, some 2 s after a stroke; the original's runs on unheard. So where in a tooth a stroke begins differs. [Why we follow the parts](../../notes/drum-k66.md#what-the-drawing-doesnt-settle).
- **Added:** keys and pads, softer strokes, START BY, and the effects.
- **Left out:** the quieter of its two output jacks, its lamps and the foot switch's socket.
- Pitch wheel and mod wheel do nothing.
- **Nobody has listened to it yet,** nor opened it in Logic.

**What it costs,** on one core of an M5 Pro at 48 kHz: next to nothing while it is silent, about 8 % with the first patch's rhythm, 11 % with the dearest patches, Hot Preamp and Two at a Time, and up to 17 % with every voice struck eight times a second. Played by hand, with every stroke of another loudness, that takes 26 % on a quiet Mac, and 39 with FINE; on a busy one nearly twice as much. In live playing with FINE, or at a host's 88.2 kHz or more, at most 18 sounds ring at once. Beyond that the weakest loudness of a voice that rings in several gives way, never the stroke just played.

How it works, with the measurements: [design](../../notes/drum-k66.md). Where the numbers come from: [findings](../../notes/findings.md#drum-k66-based-on-the-korg-mini-pops-7).
