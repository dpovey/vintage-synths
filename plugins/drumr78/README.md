# Drum-R78

A drum machine with 34 rhythms and four programs, based on the Roland CR-78 of 1978. All fourteen voices play from the original's circuits, calculated part by part.
**The rhythms are our own,** written in the styles that its buttons name, and not read from its memory chips or from Roland's printed patterns. Nobody has compared the two.

![A black panel in a dark wooden box: knobs for variations at the left, five sliders, four program buttons, a large tempo knob, a START button at the right, and two rows of coloured rhythm buttons below](../../demo/drumr78.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/drumr78/), or [hear every patch](../../demo/drumr78-presets.m4a). Bindings, effects and scripts work [the same in every synth](../../docs/using.md).

## Play a rhythm

1. Push one of the seventeen rhythm buttons, then START/STOP. TEMPO sets the speed, unless the song plays: then it goes by the song's tempo and position.
2. RHYTHM A/B chooses between each button's two versions. Three buttons have a name for each, such as A-FOXTROT and B-TANGO.
3. PUSHED TOGETHER WITH adds a second rhythm to the first. On the original you push two buttons at once.

What you change counts from the next measure, as on the original. CANCEL VOICE works at once.

| Control | What it does |
|---|---|
| VARIATION | what the varied measure has: RHYTHM the other version, BREAK a rest, 1 to 7 a fill, HB and SD a roll on the high bongo or the snare |
| MEASURE | the last of every 2, 4, 8, 12 or 16 measures is varied |
| AUTO / MANUAL | with MANUAL, only the white button asks for the variation, in the next measure. It also works with AUTO |
| BALANCE | down: bass drum without hi-hat, cymbal and maracas; up: those without the bass drum. The other voices stay |
| METALLIC BEAT | adds a ringing beat to each stroke of hi-hat and cymbal, or to every eighth while those are cancelled |
| TAMBOURINE, GUIRO | add a part of their own to any rhythm |
| CANCEL VOICE | takes out cymbal and hi-hat, bass drum, snare drum, or cow bell and claves |
| ACCENT | how much louder the accented beats are |
| FADE IN, FADE OUT | START and STOP fade, short or long; the rhythm goes on until nothing is left of it. Keys play at their full loudness meanwhile |
| START BY | SONG: it also runs whenever the song plays |
| OUTPUT | which of the two jacks you hear, see below |
| QUALITY | FINE calculates the circuits in steps half as long, for up to twice the processor time. A bounce always uses the finest |

**The guiro follows the tempo:** it scrapes for as long as its trigger lasts, which is a number of the clock's pulses. The other voices take only a trigger's start, so they sound the same at any tempo.

## Write a program

![The drawer with a program open: four rows of 96 cells for two measures, each with an instrument at its left](../../demo/drumr78-program.png)

1. Click PROGRAMS. WRITE chooses which of the four the drawer shows.
2. Each of the four tracks plays one instrument, or the accent. Drag its name to change it.
3. Click a cell to put a stroke in or take it out. There are two measures of 48 clocks. The lighter cells are sixteenths, and triplets fall on every fourth cell.
4. Push I, II, III or IV under PROGRAM RHYTHM to play it in place of the rhythm. Variations and added voices work as before.

CLEAR empties the program you are writing and asks for a second push. Programs are saved with the project and in patches.
Loading a patch leaves START BY, OUTPUT and QUALITY where they are.

## Play it from keys and pads

The notes are General MIDI's. The names along the bottom of the panel play the voices too.

| Notes (C1 is 36) | Voice |
|---|---|
| 35, **36** | Bass drum |
| **38**, 40 | Snare drum |
| **37** | Rim shot |
| **42**, 44, 46 | Hi-hat; the original has only one |
| **49**, 51, 52, 55, 57, 59 | Cymbal |
| 69, **70** | Maracas |
| **75** | Claves |
| **56** | Cow bell |
| **60**, **61** | High and low bongo |
| 62, 63, **64** | Low conga |
| **54**, 82 | Tambourine, loud and soft |
| **74**, 73 | Guiro, long and short |
| **53** | Metallic beat |

- **Velocity:** 90 to 111 plays like a step of a rhythm, and from 112 up like an accented one. Below 90 it gets quieter, which the original can't do.
- **Tambourine, guiro and metallic beat** are silent until you raise their sliders. With METALLIC BEAT up, hi-hat and cymbal keys sound it too.
- **C0 (24)** runs the rhythm while you hold it, and **C#0 (25)** asks for the variation.

## The two outputs

The original has two jacks, LOW and HIGH. HIGH is about 3 dB quieter and has more treble. OUTPUT chooses which one you hear.
APART sends both, each to an output of its own, before the effects: in Logic, add Drum-R78 as a multi-output instrument.
**With an ordinary stereo instrument, or in the app, APART is silent.** This has been tried in our test host, not yet in Logic.

## Launchkey 61

Faders 1 to 5 are VOLUME, BALANCE, METALLIC BEAT, TAMBOURINE and GUIRO; the first two knobs are ACCENT and TEMPO. The sixteen pads play notes 36 to 51.
The MK2's PLAY and STOP turn START/STOP on and off; REWIND and FAST FORWARD load the patch before and the next.

## What differs from the original

- **Rhythms and fills** are ours, as above, and so are the parts that TAMBOURINE and GUIRO add.
- **Added:** keys and pads, softer strokes, START BY, seeing a program as you write it, and the effects.
- **Left out:** writing a program by tapping along, the trigger output, the sockets for a pedal and for WS-1, the original's writing switch, and the thump when its power goes off.
- **The tambourine's pitch is a guess,** because no page of Roland's gives its coil a value. Its parts list makes it a coil of another kind than the one we use.
- **Some voices miss Roland's own test figures,** because the values that Roland printed do. The claves ring at 2366 Hz and not 2630, the rim shot is shorter and louder, and the cow bell is quieter. [The figures](../../notes/drum-r78.md#against-rolands-test-figures).
- Pitch wheel and mod wheel do nothing.

**What it costs,** on one core of an M5 Pro at 48 kHz: about 1 % while nothing sounds, 5 to 6 % with the first patch's rhythm, 12 to 13 % with Carnival Float, the dearest patch, and up to 26 % with every voice struck eight times a second, or 45 % by hand with every stroke of another loudness.

How it works, with the measurements: [design](../../notes/drum-r78.md). Where the numbers come from: [findings](../../notes/findings.md#drum-r78-based-on-the-roland-cr-78).
