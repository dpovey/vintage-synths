# Talk-E77

A vocoder: it measures how loud a voice is in 16 bands and gives another sound, the excitation, the same levels, so that the sound
speaks. Based on the EMS Vocoder 2000, with a pin matrix and band levels after the 5000's. It has oscillators and noise inside, so a voice and a keyboard
are enough. It comes as two plug-ins in one file. **None of
the steps below has been tried in Logic or MainStage yet;** both plug-ins pass the offline checks.

![Talk-E77's panel with a pin matrix over the keys](../../demo/talke77.png)

Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## Set it up

**Without a DAW:** [the app](../../docs/using.md#a-vocoder-in-the-app) plays it with a microphone.

**Play chords with a voice (Talk-E77), in Logic:**

1. Put the voice on an audio track: a recording, or a microphone with input monitoring on.
2. Make a software instrument track. In its Instrument slot choose AU MIDI-controlled Effects > Dpvy > Talk-E77.
3. In the top right of the plug-in's window, set **Side Chain** to the voice's track.
4. Select the instrument track and play while the voice sounds.
5. To hear only the vocoder, set the voice track's output to No Output. If that silences the vocoder too, send the voice to an unused bus
   and choose that bus in Side Chain.

**In MainStage:** add a software instrument channel strip with Talk-E77 in its Instrument slot, and choose the voice's audio channel strip
or a bus in Side Chain.

**Make another synth speak (Talk-E77 Insert):** put it in an Audio FX slot of the voice's own track, from Audio Units > Dpvy, and set Side
Chain to the synth's track. Set both GATEs to OFF, or choose the patch Borrowed Voice, to hear only that synth. Logic sends no
notes to a plug-in in this slot, so its own oscillator drones at OSC. PITCH.

## Controls

- **V/UV:** the lamps show whether the voice is on a vowel (V) or a consonant (UV). At V/UV a GATE lets the noise in only on consonants,
  or the oscillator only on vowels. 'S' GENERATOR makes consonants out of the sound in the side chain of Talk-E77 Insert.
- **SLEW RATE** slurs the voice as you turn it down. FROZEN holds the sound of the moment. A frozen vowel is lost when your music software switches the plug-in off and on
  or opens the project again. TIME SYMMETRY to the right starts words quickly and lets them fade slowly.
- **The pin matrix:** each column is a band of the excitation, and its pin sits in the row of the voice's band that opens it. Click a hole to
  move the pin there, and click the pin to take it out. On the diagonal the speech is plain.
- **PAUSE STUFFING** lets the excitation, or the voice itself, through between words.
- **SWELL:** the mod wheel fades from the vocoder to the voice or the excitation, as a pedal does on the original.
- **OSC. PITCH** at 261.63 Hz, the start, puts the keys in tune. PULSE is the original's thin buzz; SAW is ours and fuller.

Put the voice in at a level where the meter reaches about 0. [demo/talke77-presets.m4a](../../demo/talke77-presets.m4a) has the house patches in alphabetical
order, all
with the same words, then the one for the Doctor Who theme; [demo/talke77-insert.m4a](../../demo/talke77-insert.m4a) is Quad-R78 speaking through the insert.
The words are from a public-domain reading.

## Launchkey 61

Faders: the odd bands' levels and volume. Knobs: the speech, excitation, noise and oscillator levels, pitch, slew rate, detune and glide. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

Filters and followers are from the service manual, where it gives values. It has not been compared with a real unit.

[What comes from the circuit, what is a guess, and why there are two plug-ins](../../notes/vocoder.md).
