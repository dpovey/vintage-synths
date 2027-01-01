# Chorus-Bo85

A stereo chorus with four buttons and no knobs, for guitars, electric pianos and synths. It is based on the Boss DC-2 Dimension C, first sold in 1985. Two delays move in opposite directions: while one bends the pitch up, the other bends it down.

![Chorus-Bo85's panel: a violet steel box with four push buttons in a row, a small switch below them, a lamp and a foot switch](../../demo/chorusbo85.png)

[demo/chorusbo85-guitar.m4a](../../demo/chorusbo85-guitar.m4a) is an electric guitar, 8 seconds each: chords without the pedal and with it; then a lead without it and with it, into an overdriven amplifier.
[demo/chorusbo85-settings.m4a](../../demo/chorusbo85-settings.m4a) has a plucked string as it is and with each of the four buttons; then three chords as they are, and with button 4.
Not tried in Logic yet.

## Controls

The four push buttons are MODE in your music software:

| MODE | Goes round once in | How far the delays move |
|---|---|---|
| 1 | 3.7 s | 3 to 7 ms |
| 2 | 3.7 s | the furthest, 1.3 to 7.5 ms |
| 3 | 1.8 s | 3 to 7 ms |
| 4 | 1.3 s | 3 to 7 ms |

- **STEREO / MONO:** STEREO is the pedal with both its outputs plugged in. MONO is one plug: both delays and the dry sound come out of it, the same left and right. Take MONO for a track that must sound the same on one loudspeaker.
- **ON** is the foot switch. Off, the sound goes through unchanged.

**Things to know:**

- **It has one input,** as the original has, so a stereo track goes in as the sum of its sides. What only differs between left and right is lost.
- **One button at a time:** pressing one lets the others out. On the original, [says Boss](https://www.boss.info/products/dc-2w/), several at once gave no other sounds.
- **There is no level knob,** as on the original. Noise comes out 1.7 dB quieter than it went in with STEREO, and 0.7 dB with MONO.

## What differs from the original

The sound goes through the original's circuit, calculated from its parts, with models of its two delay chips and of the chip that squeezes the sound before them and stretches it again after.

- It doesn't hiss. The original's chips do, a little.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- How fast the original's delay chips run follows from a small oscillator, which we could only calculate. A real one may be some 10 % off either way.
- It uses 3 to 4 % of one core of an M5 Pro while something plays.

[Where each value is from, and how well it fits](../../notes/chorus-bo85.md).
