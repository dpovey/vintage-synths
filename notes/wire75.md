# Wire-75: the ondes Martenot

For whoever changes Wire-75, or wants its speakers for another synth. How to play it is in [its manual](../plugins/wire75/README.md). [Interactive diagram](wire75-flow.html): each part beside the nearest
part of a synth we already had (download it and open it in a browser). What the original did, from which source, and what is only our choice is in
[the findings](findings.md#wire-75-based-on-the-ondes-martenot).

One voice without an envelope. The right hand gives the pitch, with a ring on a wire or with keys that move sideways; the left hand gives the volume, with one key. Everything else is a mixture of seven waves and four loudspeakers.

## Decisions

| Question | Decision | Why, and what it costs |
|---|---|---|
| Which model? | The seventh, of 1975, the first with transistors | Its schematics are published, and the later instruments are built after it. The player on Radiohead's records used a student model, for which we found no technical document |
| Do two radio-frequency oscillators beat? | No. The wave is made at its own pitch | The seventh model has no such pair: one oscillator is driven by a voltage. For the older models VALVES computes the envelope of the two carriers, which is all that could be heard of them |
| How is the volume played? | EASY: how hard a key is struck, and pressure. HAND: the mod wheel, breath, pressure or an expression pedal is the intensity key | EASY is ours and marked so, for one hand on one keyboard. HAND is the original's way |
| How does the intensity key travel? | FEEL goes from the measured curve of a real one to an even one | The real one goes from nothing to full over a few millimetres, too steep for a wheel with 128 steps |
| Keys or ring? | One pitch for both. A finger on the ring takes over, and a held key takes it back with the glide of a hand | The original has a switch; ours still chooses what the keys do: step or glide |
| Which key wins? | The last, with a switch for the original's lowest | The lowest key would swallow every legato step upwards |
| What if no key is held? | Silence, with a switch for the original's way: the pitch stays, and the left hand alone is heard | MIDI players expect a key to end |
| Speakers | Four blocks in `synth-dsp`, each a mono sound in and its own sound out, with no knowledge of this synth | Ready to become an effect; no other synth uses them yet |
| Section | Up to eight players, marked as ours: each a little late, off pitch, and with a vibrato of its own | Every player costs one more oscillator, not one more set of speakers |

## Order

1. Hands, once for each sample: where the pitch is, how far the intensity key is down.
2. Players, twice for each sample: phase, seven waves, their mixture, the key's level.
3. Once: the mute, the cone, the springs, the gong, the palme, the output.

The intensity key comes before the mute and the speakers, as in the original, so springs, gong and strings go on after the key is let go.

## Targets and measurements

The targets were set before anything was measured. 48 kHz, one core of an M5 Pro.

| What | Target | Measured |
|---|---|---|
| Pitch, C1 to B7 | within 1 cent | |
| Steps in a glide | none above the wave's own slope | |
| Aliasing, each wave, C1 to B6 | under -60 dB below 16 kHz | |
| The same to B7 | under -50 dB | |
| CPU, one player and the plain speaker | 1.5 % | |
| CPU, each other speaker | 2 % | |
| CPU, eight players and all speakers | 8 % | |
| Speakers with 20 times full scale going in | never above 9 | |
| Patches | about -18 LUFS, true peak under -1.5 dBTP | |
