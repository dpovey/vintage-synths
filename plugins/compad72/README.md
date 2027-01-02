# Comp-Ad72

A compressor, a peak limiter and an expander or gate in one, for drums, voices and whole tracks. It is based on Audio & Design's F760X "Compex" of the 1970s, where a single transistor turns the sound down for all three, and whichever of them asks for most decides.

![Comp-Ad72's panel: a near-black plate with small coloured knobs in two rows, switches between them, and a meter at the right](../../demo/compad72.png)

[demo/compad72-settings.m4a](../../demo/compad72-settings.m4a) has a drum pattern as it is, compressed, limited and gated; then a voice as it is and compressed. The parts are about as loud as each other.
Not tried in Logic yet.

## Start here

1. Turn **THRESHOLD** in the lower row to the right until the needle falls by 4 to 8 dB in the loud parts.
2. Turn **OUTPUT** until it is as loud as before. There is a switch, SYSTEM, to compare.
3. To keep peaks in check as well, switch **PEAK LIMIT** to IN. Its lamp lights when it turns down by about 7 dB or more.

## Controls

- **INPUT** sets how loud the sound goes in, and so how much the compressor, the limiter and the gate do. The expander hears the sound before INPUT. **OUTPUT** comes last and changes only the loudness.
- **The meter** shows by how much the sound is turned down, from 0 at the right to 20 dB at the left.
- **STEREO COUPLING** makes both sides turn down together: the compressors, the expanders, both or neither. The limiters always go by their own side.
- **SYSTEM:** switched to OUT, the sound goes through unchanged.

**COMPRESSOR,** the lower row:

- **THRESHOLD** is from where it turns down, in dB below the limiter's level.
- **RATIO** is how firmly. 1 is off. It sets in softly: the full ratio is only reached some 10 dB above THRESHOLD.
- **COMP ATTACK:** 25, 2.5 or 0.25 ms. Slower lets the start of each note through.
- **RELEASE:** from 0.025 to 3.2 seconds. AUTO lets go quickly after a short peak and slowly after a long loud passage.

**PEAK LIMIT** is a limiter that acts within a quarter of a millisecond and lets go in about a twentieth of a second. INPUT decides how much it does.

**EXPANDER,** the upper row, turns down what is too quiet:

- **EXP** turns it down the more the quieter it is, **GATE** shuts below a level and opens above it. Both start shut.
- **THRESHOLD:** towards LO, quieter sounds get through.
- **RANGE:** by how much it turns down at most, up to 20 dB.
- **EXP ATTACK** is how fast it opens, **RELEASE** how long it takes to shut, from F (fast) to S (slow).

**Things to know:**

- **The shortest times bend the sound.** With RELEASE at .025 and COMP ATTACK at .25, the gain follows the waves of a bass note themselves. Use longer ones if it gets rough.
- **The compressor and the limiter overlap.** With THRESHOLD far to the left the limiter does most of the work.

## What differs from the original

- It is calculated from the maker's drawings of 1974. It agrees with a circuit simulator to within 0.1 dB in how far the compressor and the limiter turn down, and 0.6 dB for the expander and the gate. We found no recording of a real one to compare it with.
- The original's trimmers inside are set as its maker would, and its transistors are typical ones. Real units differ.
- RANGE is marked 0 to 20 dB, which is what the circuit does.
- **Don't mix it with the dry sound at 44.1 or 48 kHz:** it comes out about 4 samples late, 0.09 ms, and your music software isn't told. Half and half, 5 kHz drops by 17 dB at 48 kHz and by 36 at 44.1, while 1 kHz and 10 kHz stay. At 96 kHz nothing is lost.
- It doesn't hum or hiss, and has no transformers, which were an option.
- How loud a sound the original gets is up to the studio. Ours takes −18 dB in your music software as its usual level, +4 dBu.
- It takes 7 to 9 % of one core of an M5 Pro for music in stereo at 48 or 96 kHz, 10 to 11 % for loud noise with all three on, and about twice that at 192 kHz.

[Where each value is from, and how well it fits](../../notes/comp-ad72.md).
