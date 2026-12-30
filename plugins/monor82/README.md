# Mono-R82

A synth for one note at a time, with an arpeggiator, based on the Roland SH-101.

![Mono-R82's grey panel over its keyboard, with the bender at the left](../../demo/monor82.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/monor82/), or [hear every patch](../../demo/monor82-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## Playing

- **Keys:** the newest key held plays, and when you let it go the one before it comes back. VELO sets how much louder hard notes are.
- **Portamento:** at AUTO notes slide only when you hold one key while pressing the next, at ON always.
- **Bender:** goes sideways for pitch and filter and up for vibrato, by the three sliders above it, and springs back. The mod wheel does the
  same as pushing it up.
- **Hold** keeps notes going after you let go, with or without the arpeggiator.

## The arpeggiator

1. Choose Down, U & D or Up, and hold a chord. Click the lit button again to turn it off.
2. Press Hold to keep it going after you let go. The next chord takes its place.
3. Set the speed with CLOCK. At LFO it steps once per cycle of the LFO, as the original does; at a note value it follows the host's tempo, on the song's grid
   while it plays.

It plays only the keys you hold, with no octaves added. Its notes slide only with Portamento at ON.

## The panel

- **SOURCE MIXER:** pulse, saw, sub and noise can all sound at once. The sub is one or two octaves down.
- **Pulse width** goes from a square, at the bottom, to a thin pulse. Its switch chooses what moves it: the LFO, only the slider, or the envelope.
- **ENV** starts with every note at GATE + TRIG. At GATE it starts only after you let go of all keys, so notes you connect share one envelope. At LFO it starts
  again with each step of CLOCK while you hold a key.
- **VCA** at GATE lets a note sound evenly while the key is down, which leaves the envelope free for the filter.
- **WAVE FORM** is the shape of all modulation, also the bender's. Random gives steps, as a sample-and-hold does.

## Patches to start from

| Patch | What it shows |
|---|---|
| Acid Line | the VCA at GATE, the envelope on the filter, and Portamento at AUTO |
| Moving Pulse | the LFO on the pulse's width |
| Random Robot | random steps in the filter, with the envelope played by the LFO |
| Sub Floor | the sub almost alone |
| Wind | noise through a filter close to whistling |

## Launchkey 61

Faders: the mixer, envelope and volume. Knobs: the filter, LFO, width and glide. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- **Left out:** the sequencer, key transpose and the sockets.
- **Ours:** VELO, and CLOCK's note values in place of the clock socket. WAVE FORM also shapes the bender's vibrato, which is always a triangle on the original.

The pulse's width, the sub's level against the saw's and the filter's slope agree with [samples titled as an SH-101's](../../notes/recordings.md#mono-r82-and-the-sh-101), whose LFO goes faster: 40 Hz, where the manual and ours say 30.
The other ranges and curves have not been matched to a real unit. Where the numbers come from, and which are our choices: [findings](../../notes/findings.md#sound).
