# Duo-A78

A synth for one or two notes at a time, based on the ARP Odyssey Mk III.

![Duo-A78's black and orange panel, all sliders](../../demo/duoa78.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/duoa78/), or [hear every patch](../../demo/duoa78-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## Playing

- **Two keys:** oscillator 1 and the filter follow the lowest key held, oscillator 2 the highest, so two keys
  give two notes. Both must be up in the AUDIO MIXER: oscillator 1 is the blue slider, 2 the green one. How hard you play makes no difference.
- **Envelopes:** the ADSR starts again with every key you press, also while you hold another, but not when you let one go. The AR
  starts again only after you let go of all keys.
- **PORTAMENTO** slides the lowest note, and only while a key is down. The second note jumps.
- **Pads:** they bend down, add vibrato and bend up, more the lower you click. The pitch and mod wheels do the
  same. BEND RANGE, beside the keys, sets how far they bend.

## The panel

Sound goes along the row of orange boxes: AUDIO MIXER, filter, high-pass, amplifier. The sliders under a box are what goes into it or moves it, and the switch
under a slider chooses which of two things that is. The slider sets how much.

- **RING MOD** takes the noise's place in the mixer. It multiplies the two oscillators' pulses, for bells and metal.
- **SYNC** ties oscillator 2 to oscillator 1. Sweep oscillator 2 with its yellow FM slider, the switch at ADSR, and the tone tears while the note stays.
- **L.F. KYBD OFF** makes oscillator 1 a hundred times slower and takes it off the keys, so it becomes a second LFO.
- **SAMPLE / HOLD** picks a value from the S/H MIXER at each cycle of the LFO, or at each key, and keeps it until the next: random from NOISE, a
  staircase from a slow oscillator 1. OUTPUT LAG rounds the steps. Send it to a pitch or to the filter with the yellow sliders.
- **LFO REPEAT and REPEAT** let the LFO play the envelopes. At KYBD REPEAT they repeat while you hold a key, at AUTO REPEAT without one. To end
  that, switch it back or stop all notes in the host.
- **VCA GAIN** holds the amplifier open. Turn it down again if a sound won't end.
- **VCF RESONANCE** whistles by itself from half way up.

## Patches to start from

| Patch | What it shows |
|---|---|
| Two Hands | a note from each hand |
| Sync Ripper | SYNC, swept by the ADSR |
| Ring Bells | the ring modulator alone |
| Sample Rain | random steps in the filter |
| Tin Staircase | oscillator 1 at L.F., sampled into a staircase of notes |
| Robot Chatter | an envelope that repeats without a key |

## Launchkey 61

Faders: the mixer, the ADSR, the AR's release and volume. Knobs: both filters, the low-pass's envelope and sample-and-hold amounts, LFO rate, oscillator 2's
sample-and-hold or envelope amount, and portamento. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- **Left out:** the audio input and the sockets.
- **Ours:** BEND RANGE and VOLUME. The original's pads bend about five semitones, which is where BEND RANGE starts.
- **HPF CUTOFF FREQ** ends at 4.4 kHz, which is what the original's parts give; its panel says 16.

Ranges are set from the service manual and schematics. The filter's slope and the glide up agree with [samples of an Odyssey](../../notes/recordings.md#duo-a78-and-the-odyssey);
a pulse wave and a glide down in them differ a little from ours, and the rest of its sound has not been compared with a real unit. Where the numbers come from:
[findings](../../notes/findings.md#duo-a78-based-on-the-arp-odyssey-mk-iii).
