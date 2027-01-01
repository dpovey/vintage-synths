# Organ-Vo66

A transistor organ on which every key can sound at once, with drawbars for its footages and its tone. It is based on the Vox Continental, in the V301H version of 1966.

![Organ-Vo66's panel: a red-orange top, drawbars with black, white and red tips, and a keyboard with black naturals and white sharps](../../demo/organvo66.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/organvo66/), or [hear every patch](../../demo/organvo66-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## Playing

- **Every key sounds,** as many as you hold, and at full level until you let go. How hard you play makes no difference.
- **Each key closes four contacts,** one for each of the left drawbars, a few milliseconds apart. That is the click at the start and end of a note.
- **All octaves of a note stay in step,** because they come from one oscillator.
- **Wheels:** two semitones of bend either way, which the original doesn't have. The mod wheel switches the vibrato on from its middle up.
- **Sustain pedal:** holds the keys. The original has none.

## The drawbars

Pull one down to bring it in, in eight places. At 0 it is silent.

| Drawbar | What it brings in |
|---|---|
| **16', 8', 4'** | the key's note an octave below, at pitch and an octave above |
| **IV** | the mixture: up to four high notes together, 2⅔', 2', 1⅗' and 1'. They are an octave and a fifth, two octaves, two octaves and a third, and three octaves above the 8'. The 1' stops above the 37th key, the 1⅗' above the 44th |
| **FLUTES** (white) | everything that the four left ones let through, mellow: its overtones taken down |
| **REEDS** (red) | the same, bright |

Without FLUTES or REEDS nothing is heard: the left four choose the notes, these two the tone. The further the drawbars are out and the more keys you hold, the more the preamplifier bends.

## The other controls

- **VIBRATO** is on or off. It moves all notes together, by 12 to 17 cents either way.
- **SWELL PEDAL** is the loudness; a foot or expression pedal over MIDI (CC 4 or 11) turns it down from there.
- **Inside the original** are three trimmers, which a technician would set. VIBRATO SPEED goes from 5.2 to 9.6 times a second. PREAMP GAIN is the second amplifier's: turn it up for a growl, or to make soft registrations louder. TUNING is a semitone either way.

## Patches to start from

| Patch | What it shows |
|---|---|
| Everything Out | all drawbars |
| Bright Reeds | REEDS alone |
| Plain Flutes | FLUTES alone |
| Glass Mixture | the mixture, with a little 4' |
| Hot Preamp | PREAMP GAIN up, with chords |
| Small Chapel | our reverb, under EFFECTS |

Soft registrations have PREAMP GAIN turned up, so that the patches are about as loud as each other.

## Launchkey 61

Faders: the six drawbars, VIBRATO, PREAMP GAIN and SWELL PEDAL. Knobs: VIBRATO SPEED and TUNING. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- **Assumed,** as no source we found says it: the resistors between the key contacts and the drawbars (100 kΩ), which decide how soon the preamplifier bends; how far apart a key's contacts close (up to 6 ms); the supply (7.5 V, from a repairer's 8.2 V diode); and how closely the two halves of each oscillator's coil are joined (0.99), which the vibrato depends on.
- **Keys beyond the original's 49** (MIDI notes 48 to 96) go on by the same rule: below, every octave is halved once more; above, each drawbar falls silent where the generators end.
- **Ours:** the bend, the sustain pedal and the tuning by one knob. The original has a coil to tune for each of its twelve notes.
- **Left out:** percussion, which the drawings of this version don't have, and hum, hiss and dirty contacts.

The circuits are from the service manual: each of the twelve generators is solved part by part and played back, and the preamplifier is calculated from its parts as you play. They agree with a circuit simulator. Nothing compares them with a real one: [no recording](../../notes/organ-vo66.md#recordings) was good enough, and nobody has judged ours by ear. [How it is made](../../notes/organ-vo66.md); where the numbers come from: [findings](../../notes/findings.md#organ-vo66-based-on-the-vox-continental).
