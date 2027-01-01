# Phase-Mx74

A phaser with one knob. Two notches move up and down through the sound together, slowly for a swirl or fast for a wobble. It is based on the MXR Phase 90, sold from 1974, which is [known from](https://en.wikipedia.org/wiki/MXR_Phase_90) Eddie Van Halen's "Eruption".

![Phase-Mx74's panel: an orange steel box with one knob, a small slide switch and a foot switch](../../demo/phasemx74.png)

[demo/phasemx74-guitar.m4a](../../demo/phasemx74-guitar.m4a) is an electric guitar, 8 seconds each: clean chords without the pedal and then with it, as SCRIPT at 0.6 Hz; then an overdriven lead the same way. The amplifier comes after the pedal.
[demo/phasemx74-settings.m4a](../../demo/phasemx74-settings.m4a) has a plucked string as it is, as SCRIPT and as BLOCK at 0.6 Hz, and as SCRIPT at 4 Hz; then three chords as they are, and at 0.2 Hz as SCRIPT and as BLOCK.
Not tried in Logic yet.

## Controls

- **SPEED** goes from one turn in 7.5 seconds to 10 a second as BLOCK, and to 5.4 as SCRIPT: turned up further, that stays at 5.4. The faster it turns, the less far the notches move, as on the original.
- **SCRIPT or BLOCK** is which original: the first ones, with MXR's name in handwriting, or the first of those from about 1977 with it in block letters. Later ones changed again. BLOCK feeds the last stage back to the second. That makes a peak between the notches, up to 9 dB, and the upper notch shallower, so the sweep is stronger.
- **ON** is the foot switch. Off, the sound goes through unchanged.

**Things to know:**

- **It isn't quite clean.** The transistors that move the notches bend loud sounds, most of all where the sweep is lowest. Turn the track down before the pedal for less.
- **It is a little louder than the sound that comes in,** by about 1 dB as SCRIPT and 2 as BLOCK, measured with noise. Single notes can come out 5 to 9 dB louder as the sweep passes them.
- **It needs treble to work on.** Chords, electric pianos and overdriven guitars show the sweep more than a dark bass does.

## What differs from the original

The sound and the sweep both come from the original's circuit, calculated part by part. Units differ from each other: their transistors vary, and a small trimmer inside sets how low the sweep goes. Ours has the transistor that [a paper of 2014](https://dafx14.fau.de/papers/dafx14_felix_eichas_physical_modeling_of_the_.pdf) measured in a clone, and the trimmer set for the deepest even sweep.

- It hasn't been compared with a recording of a real one.
- Ours is stereo, with both sides in the same sweep. The original is mono.
- It doesn't hiss, and it doesn't tick when the sweep turns round, as the original can.
- The original has no lamp and no switch for the version.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- Switched off, the sweep goes back to where it starts. While the plug-in is on it goes on through rests, as the original's does, unless your music software stops a plug-in that has nothing to play.
- It takes 4 to 6 % of one core of an M5 Pro while something plays, up to 10 with loud noise.

[Where each value is from, and how well it fits](../../notes/phase-mx74.md).
