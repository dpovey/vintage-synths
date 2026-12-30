# Twin-Y77

Eight voices, each of two complete synths, I and II, that you mix. Most of its expression is in the keys. Based on the Yamaha CS-80.

![Twin-Y77's panel with coloured levers, two rows of small sliders and a ribbon above the keys](../../demo/twiny77.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/twiny77/), or [hear every patch](../../demo/twiny77-presets.m4a), played with velocity and pressure. Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## Touch

How hard you play and how hard you then press each set brightness and level, by an amount for each layer. Pressure can come
for each key or for the whole keyboard. For keyboards that send neither, the mod wheel presses every key you hold.

## The panel

- **Tones:** the upper row of the TONE SELECTOR chooses what I plays, the lower row what II plays. Eleven buttons in each row are fixed tones, set from the
  charts in the original's owner's manual, its resistors and a recording. PANEL plays the sliders at the top right, whose upper row is I and lower row II.
- **Memories:** MEMORIES, under the diagram, opens the lid. The four rows of small sliders are what the Memory buttons play. They take the
  place of the two panels until you close it, and are saved with the patch like any other control.

![Twin-Y77 with the lid open: four rows of small sliders in place of the two panels](../../demo/twiny77-memories.png)

- **Levers go down for more.** MIX, BRILLIANCE, RESONANCE and KEYBOARD CONTROL rest in the middle. BRILLIANCE and RESONANCE move all the filters of whatever
  tones you
  chose, fixed ones too.
- **IL and AL:** the filter's envelope starts below the slider's cutoff by IL, rises above it by AL, and settles on it.
- **RESONANCE and the resonance sliders** share the work: a slider alone reaches the full peak, and at 0 leaves a slight one that the lever, moved up, takes away.
- **D and S:** D is how long the amplifier takes to fall silent with S at 0. A sustain below 1.5 is quieter than its number says, and below 0.8 silent.
- **The sine** goes round both filters, so it stays when they close.
- **TOUCH RESPONSE:** INITIAL and AFTER beside each panel, 0 to 10. The levers in the middle add a bend up to the note when you strike, and speed, vibrato and
  wah from the sub oscillator when you press.
- **Ribbon:** drag along the strip above the keys. The pitch follows how far you go from where you started, up to an octave up or down to nothing, and returns when
  you let go. A hardware ribbon or wheel that sends pitch bend works too, by BEND RANGE.
- **Foot switch:** the sustain pedal holds notes. If you turn on SUSTAIN or PORTA/GLISS under FOOT SWITCH, it brings those in instead, as on the original.
  An expression pedal (CC 11) sets the volume, or volume and filter with EXP WAH.
- **Ours:** VOICE SPREAD, how much the voices differ in pitch, cutoff, times and level; BEND RANGE; and OFF for the sub oscillator, where the original has an input for an external signal.

## Launchkey 61

Faders: the mix, brilliance, resonance, sustain, portamento, the three amounts of pressure on the sub oscillator, and volume. Knobs: the sub oscillator,
ring modulator and tremolo. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

Ranges are calculated from the service manual's circuits. The waves, noise, resonance, amplifier and fixed tones were [compared with a recording of a real CS-80](../../notes/recordings.md#twin-y77-and-the-cs-80), by mogigrumbles on Freesound,
and corrected. The fixed tones are brighter than that unit's. Its release, filter envelope, touch, ring modulator, tremolo and chorus could not be compared.

[The signal's path, box by box](../../notes/twiny77-flow.html): download it and open it in a browser. Where the numbers come from:
[findings](../../notes/findings.md#twin-y77-based-on-the-yamaha-cs-80).
