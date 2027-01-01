# Wire-Om75

One voice that slides, based on the ondes Martenot of 1975, the seventh model. One hand gives the pitch, with a ring on a wire or with keys; the other gives the volume.

![Wire-Om75's panel: an ivory drawer for the left hand, a ring on a wire over six octaves of keys, and four loudspeakers standing on a wooden table](../../demo/wireom75.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/wireom75/), or [hear every patch](../../demo/wireom75-presets.m4a), [in this order](../../patches/README.md#wire-om75-1). Bindings, effects and scripts work [the same in every
synth](../../docs/using.md).

## Play it

The original has no envelope: a sound starts, swells and ends because the left hand presses its intensity key. VOLUME BY chooses who does that.

| | EASY, to begin with | HAND, as on the original |
|---|---|---|
| Volume | how hard you strike a key; pressure or breath swells it further, an expression pedal turns it down | the mod wheel, breath, pressure, an expression pedal or the panel's INTENSITY key, whichever is furthest |
| A key by itself | sounds | is silent |
| ATTACK and FALL | how fast the volume moves; a hard strike is up to three times as quick | FALL is how fast it ends when you let go of the key |
| Mod wheel | vibrato | volume |

- **On a Launchkey 61:** use HAND with the left hand on the mod wheel and the right on the keys. Its nine faders are INTENSITY, BREATH, MUTE, ATTACK, FALL, HAND TIME, VIBRATO, the
  speakers' balance and VOLUME; the first is an intensity key too. Its knobs are vibrato rate, VALVES, PLAYERS, LOOSE, POWER, APART, FEEL and KEY TRAVEL. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).
- **On a small keyboard such as a microKEY:** use EASY with KEYS on GLIDE and play legato: each note slides into the next. Overlapping keys keep the sound going; a
  gap ends it.
- **On a trackpad or with a mouse:** press on the dark strip and drag. Sideways is the pitch, across all six octaves; upwards is louder, and its bottom edge is nearly silent.
  Come in low, slide up into the note, and leave downwards.
- **Pressure isn't needed** for anything. If your keyboard sends aftertouch, PRESSURE chooses whether it gives volume or vibrato.
- **FEEL** at 0 is the travel of a real intensity key, which goes from almost nothing to full in a few millimetres. At 10 it is an ordinary volume control.

## Ring and keys

- **KEYS** at STEP plays each key's note at once. At GLIDE the key pulls the ring along, in about HAND TIME for an octave and less for a smaller step. The first note after a silence never glides.
- **A finger on the ring** takes the pitch from the keys. A key that is still down takes it back with a glide.
- **The pitch wheel** is the sideways movement of the original's keys: a semitone each way, up to two with KEY TRAVEL.
- **WHICH KEY** at LAST plays the newest key; at LOW the lowest, as on the original.
- **WITHOUT A KEY** at HOLDS keeps the pitch and leaves the end to the left hand, as on the original. That is for HAND, or with INTENSITY up; in EASY nothing sounds without a key.
- **VOLUME ON THE RING** at FORCE takes how hard you press a Force Touch trackpad in place of the height. If the host doesn't pass that on, the height goes on working. It has been tried with
  imitated presses only, never with a finger, so HEIGHT is the setting to begin with. At KEY the ring gives only the pitch, and INTENSITY or HAND the volume.
- **To automate a glide,** draw the parameter Ring, in semitones, and hold a key for the sound. Or set WITHOUT A KEY to HOLDS and turn INTENSITY up: the sound then starts when Ring first moves. Whichever moved last, key or automation, has the pitch.

A patch never changes how you play: VOLUME BY, INTENSITY, FEEL, PRESSURE, WHICH KEY, WITHOUT A KEY, KEY TRAVEL, VOLUME ON THE RING, TUNING and the ring's place stay as they are.

## Tones

They add up; switch on as many as you like.

| Switch | Name | What it is |
|---|---|---|
| O | onde, wave | a sine |
| C | creux, hollow | a triangle with its tips cut off: a clarinet |
| g | petit gambé | the square, much duller; g LEVEL has five steps |
| G | gambé, like a viol | a square |
| N | nasillard, nasal | a short pulse, thinner the lower you play |
| 8 | octaviant | the sine folded over, an octave up; 8 LEVEL has five steps |
| T | tutti | all of them at once but the petit gambé |

BREATH goes from the tones to a dark noise, both in the middle. MUTE is the original's felt pedal. The TRANSPOSE buttons add up and stay down until you click them again: bind them to pads to play quarter tones or trills.

## Speakers

Click a switch under a speaker. Each can sound beside the others.

- **PLAIN** is a paper cone in a cabinet.
- **SPRINGS** shake with the cone and ring on for a second or two.
- **GONG** is a metal plate in place of a cone: slow to start, and hissing when you play it hard.
- **PALME** has twelve strings on either face, one for each semitone. They answer the notes they are tuned to and stay silent for those between, so a glide wakes them one after the other.

PLAIN - REST balances the first against the others, POWER drives them all harder, and APART spreads them across the stereo picture.

## Ours

- **VIBRATO** by itself, for when no hand is free. It comes in late.
- **PLAYERS** makes a section of up to eight. LOOSE is how far they are apart in time, pitch and vibrato.
- **VALVES** adds to O the partials that earlier models had, which made their tone from two radio waves.

## What differs from the original

- **Left out:** the switch between ring and keyboard, since both always work, and the pedals, which are MIDI controllers here.
- **The transposition buttons latch.** The original's work only while they are pressed.
- **The keyboard goes from C1 to B6,** and OCTAVE at HIGH up to B7.

The tones follow published circuit diagrams, and the travel of the intensity key a published measurement. The speakers are models of our own from descriptions, and nothing has been
compared with a real ondes Martenot: [no recording was found that may be downloaded](../../notes/recordings.md#looked-at-and-not-used). [Which sources, and what is only our choice](../../notes/findings.md#wire-om75-based-on-the-ondes-martenot);
[how it is built, with a diagram](../../notes/wireom75.md).
