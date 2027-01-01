# String-A74

A string machine: every key can sound at once, through a three-line ensemble. It is based on the ARP Solina String Ensemble.

![String-A74's wooden case with a row of red tabs](../../demo/stringa74.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/stringa74/), or [hear every patch](../../demo/stringa74-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## Playing

- **Every key sounds,** as many as you hold. How hard you play makes no difference.
- **SUSTAIN LENGTH** is how long notes last after you let go, from 0.1 to 2 seconds. A new key cuts short the notes that are fading. CONTRABASS and
  CELLO always fade in 0.8 seconds.
- **CRESCENDO** sets how quietly the strings and bass start before they fade in. Low tones are there almost at once, high ones follow over a second. Only the
  first key starts a fade: let go of all keys, and lift the sustain pedal, for the next one. The brass comes in at once.
- **Wheels:** two semitones of bend either way, and vibrato.

## The registers

Each of the six tabs above the keys adds a sound. They have fixed tones and no filter knob, so you choose a sound by combining them.

| Tab | What it plays |
|---|---|
| CONTRABASS, CELLO | the lowest key held, and only on the lowest 20 keys, up to the G below middle C; the contrabass an octave below the cello. VOLUME BASS is for these two |
| VIOLA, VIOLIN | strings on every key; the violin an octave above the viola |
| TRUMPET, HORN | brass on every key, at the viola's pitch. The horn is darker and takes over from the trumpet when both are on |

- **MODULATION** is the ensemble: three copies of the sound, each moved a little out of tune. Off, you hear the bare tone, thin and still.
- **OUTPUT:** the original has two sockets: HIGH is the bright one, LOW is duller at the top.

The ensemble also comes as an effect for other tracks: [Ensemble-A74](../ensemblea74/README.md).

## Patches to start from

| Patch | What it shows |
|---|---|
| Full Strings | all four string tabs |
| Bare Dividers | MODULATION off |
| Slow Swell | CRESCENDO all the way up |
| Strings and Brass | brass that comes in with the strings |
| Dark Room | the LOW output |
| Phased Strings | our chorus, under EFFECTS, after the ensemble |

## Launchkey 61

Faders: the bass volume, crescendo, sustain, all the registers but the horn, and volume. Knobs: the horn, modulation, output and tuning. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- **Not known:** what is inside the chip with the gates; we found no data sheet and take it as ten transistors. How thin the strings are also differs from one original to the next, as a transistor was chosen for each.
- **Left out:** the noise and distortion of the delay chips.
- **Ours:** the wheels, keys beyond the original's 49, and stereo: the ensemble's three copies stand left, centre and right.

[How the original works](../../learn/stringa74/article.html), circuit by circuit; the plug-in follows that. Tone and ensemble are checked against recordings of real units. Whole patches have not been compared with
a real unit. Where the numbers come from: [findings](../../notes/findings.md#string-a74-based-on-the-arp-solina-string-ensemble).
