# Digi-C84

Eight digital lines of phase distortion: each reads a cosine at an uneven pace, and the more uneven, the brighter. There is no filter. Based on the Casio CZ-101,
whose sound files it loads and saves.

![Digi-C84's black panel with a drawn envelope for each part of both lines](../../demo/digic84.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/digic84/), or [hear every patch](../../demo/digic84-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## The panel

The original shows one number at a time in its display. Here both lines are open side by side: line 1 in blue, line 2 in red.

- **LINE SELECT:** 1 or 2 plays one line, with eight voices. 1+2' plays both and 1+1' plays line 1 twice, with four voices.
- **DCO, the wave and the pitch.** FIRST and SECOND are two waves that take turns, a cycle each, so a second one also adds an octave below. With None the first repeats. Its envelope raises
  the pitch: up to level 63 by a sixteenth of a semitone a step, and from 64 by a whole tone.
- **DCW, the warp.** It does what a filter's envelope does elsewhere: at 0 the waves from Saw to Saw Pulse are sines, at 99 every wave is what its name says.
- **DCA, the loudness.**
- **WINDOW** fades each cycle. The three Reso waves bring their own, which makes them sound like a filter that whistles; Auto leaves it so.
- **KEY FOLLOW:** of the DCW, high notes get less warp; of the DCA, they are shorter.
- **DETUNE** moves the second of two lines, by 60 fine steps, notes and octaves.
- **MODULATION** needs two lines. Ring adds line 2 multiplied by line 1; Pitch lets line 1 bend line 2; Noise bends it at random. MUTE LINE 1 leaves only what line 1 does to the other.
- **CLEAN** leaves out the original's steps, converter and filter. It sounds nearly the same, with less grain and less folding in high notes.

### The envelopes

Each has eight steps. A step goes to its LEVEL at its RATE; 99 is fastest. The step named by SUSTAIN holds while the key is down, and with Off the envelope runs through by itself while the key is down. END is the last step, and always goes to 0.
Let go of a key while the envelope holds, and it goes on with the next step; let go before that, and it jumps to the last one.

Drag a number up or down; the drawing above it follows. Its flat stretch before the upright line lasts as long as you hold the key.

### Sound files

LOAD takes the original's SysEx files (`.syx`): one tone is played, several go in the cartridge, up to 64. It reads a CZ-1's too, with the name, but not its touch settings. SAVE writes the sound on the panel. From a shell:
`scripts/synth load FILE.syx`. On Windows, loading, saving and `scripts/synth` don't work yet. A file with a damaged tone is refused whole, and the message names the tone. The format has no checksum, so a digit that is only wrong can't be noticed. The files have no room for effects, volume, portamento, solo or bend range, and tones sent as SysEx over MIDI are ignored.

## Launchkey 61

Faders: line 1's DCW levels 1 and 2 and rate 2, its DCA rates 1 and 2, line 2's DCW levels 1 and 2 and rate 2, and volume. Knobs: the four waves, fine detune, the vibrato's rate and depth, and portamento time. In a host, the MK2's ninth fader
[has to be learned](../../docs/using.md#controllers).

## What differs from the original

- It is in tune at A = 440 Hz; the original's crystal gives 442. Turn TUNE to +8 for that.
- With the sustain pedal down and no voice free, a new key takes the place of the oldest that only the pedal holds. With eight keys down, or four with two lines, a new one takes the next voice in turn, as on the original.
- The original's TONE MIX, which plays two stored tones at once, is missing, and so are its four separate MIDI channels.

How hard you press makes no difference, as on the original. LINE SELECT and SOLO let go of the keys you hold, also as there: the sound goes down in a hundredth of a second, and you strike them again.

Its waves are within 0.8 dB of recordings of a CZ-1, which has the same sound chip, in all 440 notes compared.

It is built from the service notes, the chip as others have measured it, and what the original's program does. Where the numbers come from, and how close it is: [how it is made](../../notes/digi-c84.md).
