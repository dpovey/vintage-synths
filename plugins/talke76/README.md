# Talk-E76

A vocoder with 22 bands, for a chord or another sound that speaks with your voice. Based on the full-size EMS Vocoder of 1976, later called the 5000: a
patchboard that takes many pins, two oscillators, a pitch extractor and a frequency shifter. It is the bigger sibling of [Talk-E77](../talke77/README.md), which has 16 bands and is
quicker to set. It comes as two plug-ins in one file. **None of the steps below has been tried in Logic or MainStage yet;** both plug-ins pass the offline checks.

![Talk-E76's panel: a patchboard, two oscillators, a mixer, a frequency shifter and 22 level knobs over the keys](../../demo/talke76.png)

Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## Set it up

**Without a DAW:** [the app](../../docs/using.md#a-vocoder-in-the-app) plays it with a microphone.

**Play chords with a voice (Talk-E76), in Logic:**

1. Put the voice on an audio track: a recording, or a microphone with input monitoring on.
2. Make a software instrument track. In its Instrument slot choose AU MIDI-controlled Effects > Dpvy > Talk-E76.
3. In the top right of the plug-in's window, set **Side Chain** to the voice's track.
4. Select the instrument track and play while the voice sounds.
5. To hear only the vocoder, set the voice track's output to No Output. If that silences the vocoder too, send the voice to an unused bus
   and choose that bus in Side Chain.

**In MainStage:** add a software instrument channel strip with Talk-E76 in its Instrument slot, and choose the voice's audio channel strip
or a bus in Side Chain.

**Make another synth speak (Talk-E76 Insert):** put it in an Audio FX slot of the voice's own track, from Audio Units > Dpvy, and set Side
Chain to the synth's track. It comes in at EXCITATION A. Choose the patch Through the Wall to hear only that synth. Logic sends no notes to a plug-in in this slot, so
its oscillators drone at FREQUENCY.

Set SPEECH LEVEL so that the first meter moves around 4.

## Controls

- **Knobs** go from 0 at one o'clock round to 10 at eleven o'clock, as on the original. A PITCH knob has 0 at the foot and 5 at each end.
- **The patchboard:** a row is a band of the voice, a column a band of the excitation. A pin lets the row open the column. Click a hole to put a pin in, and click the pin to take it
  out. A row or a column takes any number of pins, and the pins in a column add up. On the diagonal the speech is plain.
- **The 22 knobs** along the foot set how much of the excitation each band gets. With SPEECH PATH at EQUALISER they also shape the voice that SPEECH in the mixer lets through.
- **VCO 1 and 2:** FREQUENCY is the pitch of middle C, or of the drone if PLAYS is at DRONE. PITCH and the switch below it let the voice's own pitch move the oscillator: at CAL. by
  the same interval, at VAR. by as much as the PITCH knob says, and the other way round on its left.
- **EXCITATION A** is the sound in the side chain of Talk-E76 Insert, and silent in Talk-E76. **EXCITATION B** is the voice itself.
- **V, UV:** a gate at V opens on vowels, one at UV on consonants. The lamps show which it is now.
- **PITCH EXTRACTOR:** SET ZERO is the sung pitch that leaves FREQUENCY as it is. QUALITY at 10 suits the lowest voices; turn it down for
  a higher voice, until it starts to jump.
- **SLEW** slurs the voice as you turn it down, and at 0 holds the sound of the moment, as FREEZE does. WHEEL is how far the mod wheel turns SLEW down.
  A frozen vowel is lost when your music software switches the plug-in off and on or opens the project again.
- **FREQUENCY SHIFTER:** adds SHIFT to every frequency in the sound, so harmonics stop being harmonics. OUTPUT goes from down to up; UP MIX and DOWN MIX go from the pure sound to the shifted one.
  SQUELCH shuts it between words. SHIFTER POSITION puts it on the speech (A), on the excitation (B), after the bands (C) or after the mixer (D).
- **SQUELCH** beside it takes what leaks past the bands to 70 dB down, from 50 for the voice and 60 for the excitation.
- **BANDS** at WITHIN 3 % moves each band off its centre by up to the 3 % that the maker allowed.
- **KEY SPREAD** at 5 plays normal intervals, at 0 the same note on every key and at 10 twice the interval.

## Hear it

- [demo/talke76-presets.m4a](../../demo/talke76-presets.m4a): the patches in alphabetical order, all with the same words.
- [demo/talke76-insert.m4a](../../demo/talke76-insert.m4a): Quad-R78 speaking through the insert.
- [demo/talke76-shifter.m4a](../../demo/talke76-shifter.m4a): the same chord with the shifter off, then before the bands, then after them.

The words are from a public-domain reading.

## Launchkey 61

Faders: the level of every third band, and the volume. Knobs: speech level, slew, the levels of the oscillators and the noise, the shift, the shifter's output, and glide. In a host, the MK2's ninth fader
[has to be learned](../../docs/using.md#controllers).

## What differs from the original

- EXCITATION B was a second input for another sound.
- Keys play up to eight notes at once. The original's keyboard connection gave its oscillators one pitch each.
- The spectrum display, the sockets on the back and the voltage controls are left out. The mod wheel stands in for the external control voltages.
- Its filters match the figures in the maker's brochure. Its circuit diagrams were not found, so the followers and the voiced/unvoiced detector are the smaller Vocoder 2000's, and
  much of the rest is our choice. It hasn't been compared with a real one.

[What is specified, what is borrowed and what is ours](../../notes/vocoder-full.md).
