# Poly-S78

A synth for chords, with five or ten voices, based on the Sequential Circuits Prophet-5.

![Poly-S78's black panel in a wooden case](../../demo/polys78.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/polys78/), or [hear every patch](../../demo/polys78-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## Playing

- **Voices:** NUMBER gives the original's five voices, or ten. With all of them held, a new key takes over the one held longest.
- **UNISON** puts all voices on the newest key held, spread by DETUNE.
- **VELOCITY** has a button each for the filter and for loudness.
- **RELEASE** off ends notes at once, whatever the RELEASE knobs say.
- **GLIDE** slides each voice from the last note it played.

## The panel

- **SHAPE** buttons add up: an oscillator can give several waves at once. With all of them off it is silent.
- **POLY-MOD** lets the filter's envelope and oscillator B move oscillator A's pitch, its pulse width or the filter, in each voice. The two knobs set how much, the buttons where. With oscillator B
  at the pitch of a note it gives bells and metal.
- **SYNC** ties oscillator A to B. A sweep of A's pitch then changes the tone instead of the note: turn up FILTER ENV in POLY-MOD and press FREQ A.
- **LO FREQ** makes oscillator B a slow one for modulation, 0.1 to 40 Hz. With KBD on, that is at middle C and the keys change it. Turn OSC B down in the mixer, or you hear it tick.
- **WHEEL-MOD** chooses what the mod wheel brings in, LFO or noise, and where. INITIAL, under LFO, is how much is there with the wheel down.
- **KEYBOARD** makes the filter follow the keys: not at all, by half, or exactly. At FULL, with RESONANCE above 8, you can play the filter's own whistle.
- **VOICES:** VINTAGE sets how much the voices differ in tuning, filter and envelopes, SPREAD how far apart they stand from left to right.

## Patches to start from

| Patch | What it shows |
|---|---|
| Warm Pad | ten voices |
| Five-Stack Lead | UNISON |
| Let's Go Sync | SYNC, swept by the filter's envelope |
| Struck Metal | oscillator B on A's pitch |
| Growl Bass | oscillator B on the filter |
| Loose Rattle | oscillator B at LO FREQ |

## Launchkey 61

Faders: both envelopes and volume. Knobs: the filter, mixer, LFO and poly-mod. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- **Ours:** ten voices, DETUNE, VINTAGE, SPREAD and VELOCITY.

Several ranges are set from the service manual. Its sound has not been compared with a real unit: [no usable recording was found](../../notes/recordings.md#waiting-for-a-person). Where the numbers come from:
[findings](../../notes/findings.md#sound).
