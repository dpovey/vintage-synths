# Mono-Ob74

A synth of two oscillators and one two-pole filter, based on the Oberheim SEM 1A. It plays one note at a time, or four with a module for each. The filter is calculated part by part from the original's circuit diagram.

![Mono-Ob74's ivory panel in a wooden case: two oscillators, the filter and two envelopes in dashed boxes, with two wheels beside the keys](../../demo/monoob74.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/monoob74/), or [hear every patch](../../demo/monoob74-presets.m4a), [in this order](../../patches/README.md#mono-ob74). Bindings, effects and scripts work [the same in every synth](../../docs/using.md).

## Knobs that are off in the middle

Several knobs do one thing to the left and another to the right:

| Knob | Left | Right |
|---|---|---|
| MODULATION of a VCO | moves the pitch | moves the pulse width |
| VCO 1, VCO 2 | saw | pulse |
| EXT | noise | a square an octave below VCO 1 |
| MODULATION of the VCF | closes the filter as the source rises | opens it |

An oscillator gives its saw or its pulse, not both.

## The modules

- **VCO 1 and 2:** FREQUENCY covers four octaves in semitones, and FINE a semitone either way. PULSE WIDTH goes from thin at the left through a square to wide at the right; modulation can close the pulse altogether, and it falls silent. SYNC starts VCO 2 again with each cycle of VCO 1.
- **The switch in each VCO** picks what moves it: the LFO, EXT, or an envelope: envelope 1 for VCO 1 and envelope 2 for VCO 2. The filter's envelope is envelope 2.
- **VCF:** MODE goes from low-pass through a notch at 5 to high-pass. BAND-PASS takes the band-pass instead, and MODE then does nothing. RESONANCE rings long but never sings by itself, as on the original.
- **ENVELOPES:** DECAY is also the release. Envelope 1 plays the loudness.
- **LFO:** the knob is its rate. It is a triangle with rounded tips, 0.07 to 14 Hz. LFO RESTART starts it at the top with each key that starts the envelopes.
- **VCA** at ON keeps the sound going after you let go. It starts with the first key; stop it with all notes off or another patch.
- **SOURCES:** EXT chooses what the EXT position of the three switches is: the modulation wheel, velocity, aftertouch (AT), VCO 2 or noise. VCO 2 and noise move pitch and filter as fast as they sound.

## Playing it

- **VOICES** at 4 gives each key a whole module, with its own LFO, for up to four keys.
- **TRIGGER** at 1ST starts the envelopes only when no other key is held; at ALL, with every key.
- **VIBRATO** sets how much the modulation wheel adds to both oscillators, at the LFO's rate, whatever the switches say.
- **KEY FOLLOW** at 10 moves the filter an octave for each octave of the keys.

## Launchkey 61

Faders: attack, decay and sustain of envelope 1, then of envelope 2, VCO 1, VCO 2 and VOLUME. Knobs: the filter's FREQUENCY, RESONANCE, MODULATION and MODE, LFO, both VCOs' MODULATION, and VCO 2's FINE. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- **Ours:** noise and sub at the two external inputs, EXT's sources, key follow, vibrato, glide, bend, velocity, drift, volume and the four voices. The module has jacks and no keyboard.
- **How fast the envelope and LFO knobs turn** is our choice: the drawings give their ends, not their curves. FREQUENCY steps in semitones; the original's doesn't. It covers four octaves, as the drawing's resistors make it; the owner's manual says five.
- **BAND-PASS** is a switch. On the module it is a click at the left end of the knob that is MODE here.
- **The panel** is arranged as the module's face. PLAY, SOURCES and OUTPUT at its sides are ours, and the fine tuning has a knob of its own; on the module it is the top of the FREQUENCY knob.

The filter agrees with [ngspice, a circuit simulator](../../notes/mono-ob74.md#what-was-checked), and so do the formulas for the rest. **It hasn't been compared with a real one:** we found hardly any recording of an original, so all we claim is the drawing. [How it is made](../../notes/mono-ob74.md), and [where the numbers come from](../../notes/findings.md#mono-ob74-based-on-the-oberheim-sem-1a).
