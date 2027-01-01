# Organ-H55

A tonewheel organ with a rotating loudspeaker: every key can sound at once, through nine drawbars. It is based on the Hammond B-3 and C-3 of 1955 and on the Leslie 122 cabinet.

![Organ-H55's panel: a walnut case, drawbars with brown, white and black tips, white tablets, two round switches and five octaves of keys](../../demo/organh55.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/organh55/), or [hear every patch](../../demo/organh55-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

**Its tone hasn't been checked against a real organ.** We found no free recording of single drawbars without a loudspeaker. Its circuits are from the service manual and agree with a circuit simulator.

## Playing

- **Every key sounds,** as many as you hold, and at full level until you let go. The more keys you hold, the softer each one gets, as in the original.
- **Each key closes nine contacts,** one for each drawbar, not quite together. That is the click at the start and end of a note. A key that is struck hard closes them sooner, but is no louder.
- **Keys 36 to 96** (the white keys on the panel) are the original's manual. Above it the highest octave repeats, by the original's own rule.
- **Keys 24 to 35** (the octave with the colours the wrong way round) play the pedals, with two drawbars of their own.
- **Mod wheel:** from its middle up the rotor goes fast, or slow if it was fast.
- **Pitch wheel:** two semitones either way. **Sustain pedal:** holds the keys. The original has neither.

## The drawbars

Pull one down to bring it in, in eight places. At 0 it is silent.

| Drawbar | What it brings in, from the key's own note |
|---|---|
| **16'** and **5⅓'** (brown) | an octave below, and a fifth above |
| **8'**, **4'**, **2'**, **1'** (white) | the note, and one, two and three octaves above |
| **2⅔'**, **1⅗'**, **1⅓'** (black) | an octave and a fifth, two octaves and a third, and two octaves and a fifth above |
| **Pedals 16'** and **8'** | the pedals' low and higher tones |

A registration is often written as nine digits, from left to right: 88 8000 000 is the one this organ starts with.

## Percussion, vibrato and volume

| Control | What it does |
|---|---|
| **PERCUSSION** | adds one harmonic that dies away. It strikes only when no other key is down, so play detached. It switches the 1' drawbar off |
| **VOLUME** (percussion) | SOFT: the percussion is softer. At NORMAL the drawbars are softer instead, by about 3 dB in the middle of the keys and more in the bass |
| **DECAY** | how soon it dies away |
| **HARMONIC** | SECOND is an octave above the note, THIRD an octave and a fifth |
| **VIBRATO** | V-1 to V-3 bend the pitch more and more. C-1 to C-3, the chorus, add the plain sound to it |
| **MANUAL**, **PEDALS** | which of them have the vibrato |
| **VOLUME** | SOFT makes the whole organ softer |
| **EXPRESSION** | the foot's pedal; an expression pedal over MIDI (CC 4 or 11) turns it down from there. It leaves bass and treble louder than the middle, and is never quite silent |
| **TONE** | takes treble away. In the original it is inside, on the amplifier |
| **TUNING** | a semitone either way. The original can't be tuned |

## The cabinet

With **CABINET** off you hear the organ's own output.

- **ROTOR** turns a horn for the treble and a drum for the bass: STOP, SLOW or FAST. The horn gets there in about two seconds, the drum in about ten.
- **CAB. VOLUME** drives its valve amplifier. Turned up, it growls.
- **MIC DISTANCE** goes from 30 cm to 3 m, and **MIC WIDTH** from both microphones in one place to one on either side. Near and wide swings most.
- **LEVEL** is the loudness after everything.

## Patches to start from

| Patch | What it is |
|---|---|
| First Three | the first three drawbars, percussion on the third harmonic, chorus |
| Long Blue Pad | low and plain, for long chords |
| Slow Ballad | soft, with a slow percussion |
| Stopped Flute | like a wooden pipe; the rotor stands still |
| Thin Reed | the middle drawbars, V-2 |
| Outer Two | only the lowest and the highest drawbar, chorus |
| Shouting Chords | four low ones and the highest, rotor fast |
| Everything Out | all nine, rotor fast |
| Growl | the cabinet far up |
| Close Microphones | two microphones near the cabinet, one on either side |
| Pedals and Manual | pedals under the left hand |
| Straight from the Line | no cabinet; chorus and our reverb |

Switching PERCUSSION while keys are down makes a small thump, as in the original's circuit.

## Launchkey 61

Faders: the nine drawbars. Knobs: EXPRESSION, CAB. VOLUME, MIC DISTANCE, MIC WIDTH, TONE, TUNING and LEVEL. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

**Cost:** 5 to 12 % of one core of an M5 Pro while something plays, and up to 15 % with every key down and everything on. Next to nothing when silent.

## What differs from the original

- **Assumed,** as no source we found says it: how far apart a key's contacts close (1.5 to 21.5 ms), how deep the drum's tremolo is, how the cabinet's walls reflect, the stray capacitance that decides how much softer the drawbars get with percussion, and a few parts that the drawings don't give in numbers. [The list](../../notes/organ-h55.md#assumed).
- **Left out:** the second manual, the upper 13 pedals, the preset keys, the way back of percussion's harmonic to its drawbar through a valve, reverb, hum and the motors' noise.
- **Ours:** the bend, the sustain pedal, the tuning and the microphones.

[How it is made](../../notes/organ-h55.md); where the numbers come from: [findings](../../notes/findings.md#organ-h55-based-on-the-hammond-b-3-and-the-leslie-122).
