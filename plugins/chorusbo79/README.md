# Chorus-Bo79

A mono chorus with two knobs, for guitars, basses and electric pianos. It is based on the Boss CE-2 of 1979: a copy of the sound comes 4 to 5 ms late, and the delay goes up and down, so the copy's pitch bends a little against the dry sound.

![Chorus-Bo79's panel: a light blue pedal with the knobs RATE and DEPTH at the top, and a foot switch with a red lamp](../../demo/chorusbo79.png)

[demo/chorusbo79-guitar.m4a](../../demo/chorusbo79-guitar.m4a) is an electric guitar, 8 seconds each: chords without the chorus and with it; then a lead without it and with it, into an overdriven amplifier.
[demo/chorusbo79-settings.m4a](../../demo/chorusbo79-settings.m4a) has a plucked string as it is, with a slow and deep chorus, with both knobs in the middle, and with a fast one; then three chords as they are, and with the slow one.
Nobody has listened to it yet, neither alone nor beside a real one, and it hasn't been tried in Logic.

## Controls

- **RATE:** how often the delay goes up and down, from 0.32 to 3.6 times a second. Type a number for an exact rate.
- **DEPTH:** how far it goes, and so how much the pitch bends. Down, the delay stands nearly still at 4.7 ms, and you hear a hollow, steady sound. Up, it goes between 3.6 and 5.6 ms.
- **ON** is the foot switch. Off, the chorus is gone after about 40 ms, and you hear the dry sound alone.

## Settings to start from

| For | RATE | DEPTH |
|---|---|---|
| Slow and wide, under chords | 0.5 Hz | 80 % |
| A steady shimmer | 1.9 Hz | 50 % |
| A wobble, like a rotating speaker | 3 Hz | 60 % |
| A hollow sound that hardly moves | 0.32 Hz | 0 |

## Things to know

- **It is one pedal with one input and one output.** Left and right are added together, and the result is mono. For a stereo chorus take [Chorus-Bo85](../chorusbo85/README.md) or [Chorus-R79](../chorusr79/README.md).
- **There is no knob for the mix,** as on the original. The chorus is a little softer than the dry sound: by 2 to 3 dB from 400 Hz up, and by 5 dB at 120 Hz.
- **It can come out louder than it went in,** by up to 5 dB for a steady tone at the pitches where the two add up, and much softer where they cancel. The peaks of a bright sound can rise by 10 dB and more.
- **The dry sound goes through the pedal as well.** It comes out a third of a decibel softer, and its treble starts to distort when the track peaks near 0 dBFS.
- **The sweep goes on in silence,** so the same note doesn't always begin at the same place in it. When your music software starts the plug-in again, as for a bounce, it begins anew.

## What differs from the original

The sound goes through the original's circuit, calculated from its parts.

- RATE in hertz is ours.
- How loud a sound the delay chip takes before it distorts is a guess: its data sheet doesn't cover a 9 V supply.
- It doesn't hiss, and none of the chip's clock is in the sound.
- Real ones differ in how long their delay is. Ours follows [one that somebody measured](../../notes/chorus-bo79.md#the-sweep).
- It uses about 4 % of one core of an M5 Pro while something plays, up to 8 % for loud noise, and next to nothing at rest.

[Where each value is from, and how well it fits](../../notes/chorus-bo79.md).
