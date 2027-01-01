# Digi-Y83

Six sine-wave operators, joined by one of 32 algorithms: the lower ones are heard, the others change their tone. Sixteen voices. Based on the Yamaha DX7,
whose patch files it loads.

![Digi-Y83's brown panel with rows of turquoise buttons](../../demo/digiy83.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/digiy83/), or [hear every patch](../../demo/digiy83-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## The panel

![Digi-Y83 with its editor open](../../demo/digiy83-editor.png)

- **Playing:** the 32 buttons play the first 32 of the synth's own voices, or the cartridge's after you press CARTRIDGE. A click on
  the display lists them all.
- **Editing on the panel**, as on the original: press EDIT and the buttons take the functions printed in lilac, press FUNCTION and
  they take the brown ones. Then move DATA ENTRY, or press NO and YES. A button with several values, such as EG RATE, goes to the next
  one each time you press it. OPERATOR SELECT chooses the operator. EDIT again compares with the voice as it was.
- **Editing in the drawer:** EDITOR opens it under the keys, with every value. Drag a box up or down; double-click it for its default.
- **Patch files:** LOAD takes the original's SysEx files (`.syx`): a bank of 32 voices goes in the cartridge, a single voice is played.
  SAVE writes the cartridge as such a file. STORE and then a number keeps the voice you hear in the cartridge, which is saved with
  the project. From a shell: `scripts/synth load FILE.syx`. On Windows, loading, saving and `scripts/synth` don't work yet. A damaged file is refused. The files have no room for effects, volume or
  the function settings, and voices sent as SysEx over MIDI are ignored.
- **ORIGINAL or CLEAN** (function button 8): ORIGINAL computes with the chip's tables, at its sample rate, and rounds as its converter did, which
  leaves a fine grain in loud and fading notes. CLEAN is the same synth without the rounding.

## Touch and controllers

How hard you play matters most, by an amount set for each operator. The mod wheel, foot control (CC 4), breath
control (CC 2) and the keys' pressure (channel aftertouch) each have a range and three switches: pitch, amplitude and EG bias, which
opens the operators that have amplitude sensitivity. The wheel and the pressure start out as vibrato.

## Launchkey 61

Faders: the six operators' output levels, feedback, LFO speed and volume. Knobs: the algorithm, the LFO's two depths and delay, operator 1's decay and
release, transpose, and portamento time. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- A seventeenth note takes the place of the oldest; the original drops it.
- Voices can't be renamed.

It is built from published studies of the sound chip and its firmware, and checked against another open-source engine. Its sound has not been compared with
a real unit. Where the numbers come from: [findings](../../notes/findings.md#digi-y83-based-on-the-yamaha-dx7).
