# Filter-Sy75

A filter pedal for any track: it lifts one band of the sound out of the rest, as a wah does that stands still, and overdrives it when GAIN is up. Based on the Systech Harmonic Energizer, a rare pedal of the 1970s that [Frank Zappa and Adrian Belew](https://delicious-audio.com/interchange-noises-on-air/) played.

![Filter-Sy75's panel: a blue steel box with four knobs, and a foot switch with a lamp](../../demo/filtersy75.png)

[demo/filtersy75-guitar.m4a](../../demo/filtersy75-guitar.m4a) is an electric guitar, 8 seconds each: chords without the pedal and then with it as it starts, through a clean amplifier; then a lead without it and with it, with a narrow peak and GAIN at 80 %, through an overdriven one.
[demo/filtersy75-settings.m4a](../../demo/filtersy75-settings.m4a) has a plucked string as it is, with the pedal as it starts, with BANDWIDTH at 95 %, with FREQUENCY turned up slowly as well, and with GAIN all the way up.
Not tried in Logic yet.

## Controls

- **FREQUENCY:** where the peak is, from 110 Hz to 1.1 kHz, and at about 460 Hz in the middle. Automate it for a slow wah.
- **BANDWIDTH:** turned up, the peak is narrower and higher, as on the original. Turned down, it is a broad hump, 16 dB softer at its top.
- **GAIN:** how loud it comes out of the filter. It does nothing else until the circuit runs out of volts; from there on it is an overdrive, hard and with odd harmonics, of whatever is near the peak. With FREQUENCY in its lowest tenth, loud sounds overdrive the filter itself a little, even with GAIN down.
- **VOLUME:** how loud it leaves the pedal. Turn it down as you turn up GAIN or BANDWIDTH: with all knobs up, a soft note at the peak comes out 36 dB louder, and a full-scale one goes 12 dB over full scale.
- **ON** is the foot switch. Off, the sound goes through unchanged.

**Notes at the peak jump out.** With BANDWIDTH up, a note there comes out up to 15 times louder than one an octave away, and clips first. Set FREQUENCY to the key of the song, or between its notes.

## What differs from the original

The sound goes through the original's circuit, calculated part by part. The maker's own drawing wasn't found: the values are those that somebody read in one original, as two makers of copies drew them again. No usable recording of a real one was found, so it was only checked against its circuit.

- **One resistor is uncertain.** In the drawing made from the original, BANDWIDTH hardly does anything. Ours has the value of both copies, a tenth of it, with which it does. With the drawing's, the peak would be about 8 dB higher with BANDWIDTH at half, and the same all the way up.
- The original has no VOLUME; copies have one.
- The original's foot switch left its first transistor in the way. Off, ours is the sound unchanged.
- How loud it can get before it clips depends on the battery and the chips. Ours has a fresh battery, and how near its chips get to the battery's ends is our estimate: the clipped sound of a real one may be 1 dB louder or 4 dB softer.
- Ours is stereo, with one circuit for each side and the same knobs for both. The original is mono, so a wide sound stays wide here.
- It doesn't hiss or hum by itself. Hiss in the recording comes up with GAIN.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- With a guitar it takes 3 % of one core of an M5 Pro, and 6 % at 192 kHz. Loud noise takes about twice as much.

[Where each value is from, and how well it fits](../../notes/filter-sy75.md).
