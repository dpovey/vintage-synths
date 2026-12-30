# Quad-R78

A synth with four voices, an arpeggiator and an ensemble, based on the Roland Jupiter-4.

![Quad-R78's grey panel between wooden ends, with a row of coloured buttons under the keys](../../demo/quadr78.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/quadr78/), or [hear every patch](../../demo/quadr78-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## Playing

How the keys reach the four voices is set by the buttons under them:

| Button | What it does |
|---|---|
| Poly 1 | each key takes the next voice in turn, so that notes ring on over each other |
| Poly 2 | each key takes the lowest free voice, so a phrase of single notes stays on one |
| Unison 1 | all four voices on the lowest key held |
| Unison 2 | the four shared between the keys you hold: all on one key, two each on two |

- **A fifth key,** in Poly 1 and 2, takes over the voice that has been held longest. How hard you play makes no difference.
- **Bender:** it springs back. Three switches choose what it does to the pitch, the filter and the level: at BEND it bends them, by BEND SENSITIVITY; at LFO it brings in the LFO, by LFO MODULATION.
- **Mod wheel:** brings in the LFO where a switch is at LFO, and vibrato if none is.
- **PORTAMENTO** has a switch under its knob. It goes at a steady speed, so a wide interval takes longer than a narrow one.

## The arpeggiator

1. Push Up, Down, Up & Down or Random and hold a chord. It repeats the keys, in the order you pressed
   them, over up to four octaves, and climbs no higher than the top C.
2. Set its speed with the RATE slider in TRIGGER, 1 to 25 steps a second. To follow the host's tempo, put the ARPEGGIO switch at EXT and choose a note value on EXT CLOCK.
3. HOLD keeps it going after you let go. The next chord takes its place.
4. To stop it, push a Poly or Unison button.

The same clocks can step the filter at random: turn up VCF MOD in TRIGGER, and choose the clock with the VCF switch. It works in every mode.

## The panel

- **SUB** adds a square an octave down. With WAVE FORM at OFF you hear it alone.
- **PW** has four widths, from a square to a thin pulse, for the pulse only. At MOD the LFO moves it, up to the width you chose.
- **LFO:** DELAY TIME holds it back after the first key of a phrase, by up to 10 seconds. LFO BEND moves its speed, far more at WIDE. At FAST it
  reaches 80 Hz, where vibrato becomes a tone of its own.
- **KYBD FOLLOW** makes the filter follow the keys, exactly at 3 and almost not at 0. RES whistles from 7.5; at 3 you can play the whistle.
- **POLARITY** turns the filter's envelope upside down.
- **LEVEL** in VCA distorts when it is high and you play chords. Use VOLUME to make the synth louder without that.
- **ENSEMBLE** is a deep, slow stereo chorus.

## Patches to start from

| Patch | What it shows |
|---|---|
| Octave Runner | the arpeggiator at its own speed |
| Dotted Lanterns | the arpeggiator in the song's tempo |
| Random Stars | Random |
| Stepping Filter | random steps in the filter, on held chords |
| Four on One | Unison 1 |
| Whistle | the filter played as an oscillator |

[Ten more](../../patches/README.md#quad-r78) are the original's presets, from its factory sheet.

## Launchkey 61

Faders: both envelopes and volume. Knobs: both filters, the filter's envelope and LFO amounts, the trigger and LFO rates, and vibrato. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- **Left out:** the OVERLOAD light, and the buttons for presets and memories, whose place the patch display takes.
- **Ours:** EXT CLOCK chooses a note value of the song, where the original has a socket for a clock.

Ranges are set from the service notes, and waves, voice spread and glide checked against [recordings of two real units](../../notes/recordings.md#quad-r78-and-the-jupiter-4). Whole patches have not been compared with a
real unit. Where the numbers come from: [findings](../../notes/findings.md#quad-r78-based-on-the-roland-jupiter-4).
