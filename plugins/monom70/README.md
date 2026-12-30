# Mono-M70

A synth for one note at a time, with three oscillators and a ladder filter, based on the Minimoog Model D.

![Mono-M70's black panel in a wooden case, with two wheels beside the keys](../../demo/monom70.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/monom70/), or [hear every patch](../../demo/monom70-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## Playing

- **Keys:** the lowest key held plays, and how hard makes no difference. The contours start again only after you let go of all keys, so notes you connect run on
  from each other.
- **Beside the keys:** GLIDE switches the slide on, and the GLIDE knob sets how long it takes. DECAY lets notes fade after you let go, as long as DECAY TIME says;
  off, they stop at once.
- **Pitch wheel:** a fifth either way. **Mod wheel:** how much modulation, whose source and target you set on the panel. If the wheel does nothing, check that one of the two
  MODULATION switches is on.

## The panel

- **OSCILLATOR BANK:** RANGE sets the octave of each, and the big knobs tune oscillators 2 and 3 up to seven semitones from the first. A little off zero makes the sound thicker.
- **MIXER:** a level and a switch for each source. Three loud oscillators overdrive the filter, which is part of the sound; turn them down for a clean one.
- **OSC. 3 CONTROL** off takes oscillator 3 away from the keys, so that it can modulate; its knob then covers a far wider range, down to 0.1 Hz at LO. Take it out of the
  mixer too, unless you want to hear it.
- **MODULATION MIX** fades from oscillator 3 to noise. OSCILLATOR MODULATION and FILTER MODULATION send it to the pitch and the filter.
- **KEYBOARD CONTROL 1 and 2** make the filter follow the keys: by a third, by two thirds, and with both on exactly.
- **EMPHASIS** above about 8 makes the filter whistle. With both KEYBOARD CONTROL switches on you can play the whistle.
- **CONTOURS:** the upper row moves the filter, by AMOUNT OF CONTOUR; the lower one is loudness. DECAY TIME is also the time a note takes to fade after you let go.
- **DRIFT** sets how far the oscillators wander. At 1, where it starts, they are as steady as in recordings of an original; at 10 they wander by about 0.25 %.
- **A-440** sounds a note to tune other instruments to. Turn it off again: it sounds without a key.

## Patches to start from

| Patch | What it shows |
|---|---|
| Three-Saw Lead | three oscillators a little apart |
| Round Bass | DECAY off, for notes that stop at once |
| Filter Whistle | the filter played as an oscillator |
| Metal Growl | oscillator 3 on the filter, at the speed of a note: turn the mod wheel up |
| Slow Wind | noise, with a slow oscillator 3 on the filter: turn the mod wheel up |
| Zap Tom | the contour on a whistling filter |

## Launchkey 61

Faders: the mixer, contours and volume. Knobs: the filter, attacks, tuning of oscillators 2 and 3, and glide. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- **Left out:** the headphone output and the input for other instruments.
- **Ours:** DRIFT, in the place of the headphone volume.

Ranges are set from the published specification, waveforms and drift from recordings of a real unit. Filter drive and whole patches have not been compared
with a real one. Where the numbers come from: [findings](../../notes/findings.md#mono-m70-based-on-the-minimoog-model-d).
