# Flange-Eh78

A flanger for any track: from a slow whoosh through chords to a metallic ring that stands still. It is based on the Electro-Harmonix Deluxe Electric Mistress, first sold in 1978, and a delay chip like the original's makes the sound.

![Flange-Eh78's panel: a green steel box with three knobs in a row, a small switch below them, a lamp and a foot switch](../../demo/flangeeh78.png)

[demo/flangeeh78-guitar.m4a](../../demo/flangeeh78-guitar.m4a) is an electric guitar, 8 seconds each: chords without the pedal and with it; then a lead without it and with it, into an overdriven amplifier.
[demo/flangeeh78-settings.m4a](../../demo/flangeeh78-settings.m4a) has a plucked string as it is, with a slow sweep, with a quick and narrow one, and with the sweep stopped; then three chords as they are, and with a slow sweep and much COLOR.
Not tried in Logic yet.

## Controls

- **COLOR:** how much of the sound goes round again. At 0 the sweep is soft and hollow; further up it whistles and rings. It doesn't howl by itself.
- **RANGE:** how far the sweep goes. With the switch at FILTER MATRIX it is instead the place where the sound stands still: down is high and thin, up is low and hollow.
- **RATE:** how fast it sweeps, from once in 22 seconds to 12 times a second. The faster, the less far it gets.
- **FLANGE / FILTER MATRIX:** at FILTER MATRIX the sweep stops, and RANGE is yours to turn or to automate.
- **ON** is the foot switch. Off, the sound goes through unchanged.

**Things to know:**

- **It needs something to work on.** Chords, distortion, noise, cymbals and bright synths show the sweep; a single soft note hardly does. On a guitar, put it after a distortion pedal for the strongest effect.
- **For a chorus,** turn COLOR down, RANGE to about 30 % and RATE to about 2.7 Hz.
- **Automate RANGE at FILTER MATRIX** to put the sweep where the song wants it.
- **There is no level knob,** as on the original. Noise comes out 3.5 dB quieter than it went in with COLOR down, about as loud with it a little past the middle, and 3.5 dB louder with it up.

## What differs from the original

The sound goes through the original's circuit, calculated from its parts, and through a model of its delay chip, set by the chip's data sheet. The chip takes its samples at its own pace, as the real one does, so what that adds to the sound is there too.

- Ours is stereo, with both sides swept together. The original is mono, so a wide sound stays wide here.
- It doesn't hiss. The original's chip does.
- The original was adjusted inside by hand, one by one. Ours is set as its maker's instructions of 1979 say.
- The lamp is ours.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- It takes about 2 % of one core of an M5 Pro for a guitar, and up to 4 % where the delay is shortest.

[Where each value is from, and how well it fits](../../notes/flange-eh78.md).
