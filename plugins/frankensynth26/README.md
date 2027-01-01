# Frankensynth-26

A synth made of the others' parts. Each voice has fixed slots; the plate in a module says which synth its part comes from. Click the
plate for the next part, and the module takes on that synth's face and the controls the part has.

![Frankensynth-26's panel: modules in the colours of the synths they come from, joined by cables](../../demo/frankensynth26.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/frankensynth26/). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## The panel

- **Slots:** two oscillators, a high-pass, a filter, two envelopes, an LFO, sample-and-hold, a ring modulator, an amplifier and a chorus. The mixer
  is ours; its RING MOD is Duo-A78's, of the two oscillators' pulses. Octa-Ob80 gives only its two-pole filter, Twin-Y77 its filter pair, ring modulator and
  chorus or tremolo, Bass-R81 its
  filter, Grid-E71 its oscillators' shapes and its filter, and Mono-K78 both versions of its low-pass and high-pass. That high-pass is the only one in its slot
  with a resonance.
- **Parts** come from Mono-R82, Poly-S78, Mono-M70, Poly-R82, Duo-A78, Quad-R78, Digi-Y83, String-A74 and Table-P82, and those just named. [All of them, slot by slot](../../notes/modular.md#slots-and-their-parts).
- **Digi-Y83 as an oscillator** is two of its operators: one plays the note, the other modulates it. RATIO sets the second one's
  pitch, INDEX how far it bends the first and so how bright the sound is, and FEEDBACK roughens it. The index has its own attack, decay and
  sustain. Route Velocity to Index 1 or 2 for a sound that opens with touch.
- **String-A74 as an oscillator** takes all its notes from one clock, so octaves stay in step however many keys you hold, and DRIFT doesn't reach
  it. 8' is the note, 4' the octave above, and SUB the octave below. MELLOW keeps the gates partly closed, which dulls the sound. The registers'
  own filters aren't here: the filter slot takes their place.
- **Table-P82 as an oscillator** has six of its wavetables: Opens, Synced, Folds, Vowels, Choir and Bells. PLACE IN TABLE chooses the wave, and PLACE LFO or
  the matrix's Width moves it.
- **Grid-E71 as an oscillator** has a SHAPE for each wave: the sine bends into a row of arches, the triangle leans until it is a saw, the other way than in Grid-E71, and the pulse narrows.
  The saw has none.
- **Changing a part keeps the settings.** The cutoff stays at the same frequency, and a control the new part lacks comes back with
  the old one. Notes go on sounding.
- **Twin-Y77's filter** is a high-pass and a low-pass, each with its own resonance. Bring them together for a narrow band. What moves the low-pass
  moves the high-pass too, a third to half as far; keys, and a row to Resonance, move both alike. Filter HP, in MODULATION, moves only the high-pass.
- **RING MODULATOR** holds Twin-Y77's: a tone that multiplies all you play together. Slow, it throbs; fast, it clangs. DEPTH lets its ATTACK and
  DECAY sweep the speed, once for each phrase.
- **MODULATION:** six rows, each with a source, a destination and an amount either way. Drag a box up or down, or click its
  arrows. Pressure is one of the sources. Oscillators and noise move their destination at audio rate. The first row starts as vibrato on the mod wheel.
- **MODE:** eight voices, one, or all eight on one key. DETUNE appears in Unison.
- **CABLES,** at the top, shows the [patch cables](#cables) in full, dimmed, or only their plugs. Point at a jack to see its own cables anyway.
- **House patches:** each combines parts that no other synth here has together. Hear them in
  [demo/frankensynth26-presets.m4a](../../demo/frankensynth26-presets.m4a), in alphabetical order; [the list](../../patches/README.md#frankensynth-26) says what
  each is made of.

## Cables

The strip below each module holds its jacks; outputs stand on a light plate. Plugging works [as on Mono-K78](../monok78/README.md#patch-cables), and any
output goes to any
input.

- **With no cable, the synth is connected as ever.** A plug in an input takes the place of what comes there from inside; pull it out and that comes back.
- **A cable sets where a signal goes, and the knob how much.** A cable in the filter's LFO jack moves the cutoff by what the LFO knob is set to, and does
  nothing at 0.
- **ROW 1 to ROW 6** replace the FROM of a row in MODULATION, so a cable can reach every destination there, by any amount.
- **Loops are allowed,** and get about as loud at most as the synth can be without cables. With everything turned up that is loud: turn VOLUME down first.
- **No key, no sound:** envelope 2 still ends each note, whatever is plugged into its LEVEL.
- **Each voice has its own set of cables.** After VOICES the sound of all keys is one signal, and a cable from there back into the voices feeds all of them.
- **Changing a part leaves its cables in.** A jack that the new part has no use for does nothing until a part that has one is back.

| Cables | What they do | Patch |
|---|---|---|
| MIX to the filter's IN, the high-pass's OUT to ADD under ENVELOPE 2 / AMP | the two filters side by side, not one after the other | Split Tide |
| the filter's OUT to oscillator 1's WIDTH | the filtered sound bends the wave it is made from | Tail Eater |
| OSC 2 to the same ADD | the second oscillator goes past the filter | Clear over Dark |
| OSC 1 to the sample and hold's IN, OSC 2 to its TRIG, S&H to the mixer's OSC 1 | a low sample rate, with its false tones | Cheap Clock |
| LFO to envelope 1's GATE | the envelope starts again at every turn of the LFO | Rain Gutter |
| the chorus's OUT to the mixer's NOISE | the whole sound comes back into each voice's filter | Long Corridor |

[The design](../../notes/modular.md) says how to add a part or a jack.

## Launchkey 61

Faders: both envelopes and volume. Knobs: the filter's cutoff, resonance and envelope amount, drive, both oscillators' levels, the mixer's RING MOD and LFO rate. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).
