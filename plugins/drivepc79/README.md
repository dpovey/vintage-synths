# Drive-Pc79

A distortion pedal for any track. It goes from slight grit to a thick wall that is nearly a fuzz, and one FILTER knob takes the edge off. It is based on the ProCo Rat, first sold in 1979 and [known from](https://en.wikipedia.org/wiki/Pro_Co_RAT) Jeff Beck, Kurt Cobain and Graham Coxon.

![Drive-Pc79's panel: a black steel box with three knobs in a row, a lamp and a foot switch](../../demo/drivepc79.png)

[demo/drivepc79-guitar.m4a](../../demo/drivepc79-guitar.m4a) is an electric guitar, 8 seconds each: chords without the pedal and then with DISTORTION at 15 %; then a lead without it and with 75 %. The amplifier after the pedal stays clean.
[demo/drivepc79-settings.m4a](../../demo/drivepc79-settings.m4a) has a plucked string as it is, with DISTORTION at 10, 40 and 100 %, and at 100 % with the FILTER all the way up; then three chords as they are, and with DISTORTION at 10 %. The parts are about as loud as each other.
Not tried in Logic yet.

## Controls

- **DISTORTION:** how much the sound is amplified before two diodes clip it. At 0 only loud sounds get dirty; from about 50 % nearly every note clips, and turning further adds sustain and bass more than dirt.
- **FILTER** works backwards, as on the original: **up is darker.** At 0 nothing is taken away, at 50 % what is above 2.9 kHz, at 100 % what is above 475 Hz.
- **VOLUME:** all the way up is the pedal's full output. At 70 %, where it starts, music at an ordinary level comes out about as loud as it went in with DISTORTION at 50 %.
- **ON** is the foot switch. Off, the sound goes through unchanged.

**Things to know:**

- **Soft sounds come up a lot.** With DISTORTION at half, a sound 20 dB softer comes out nearly as loud. Hiss and hum come up with it.
- **How loud the track is decides how dirty it gets,** most of all with DISTORTION low. Turn the track down before the pedal for less.
- **Chords get rough quickly:** the notes make new ones between them. Try DISTORTION at 10 to 20 %, or play two notes.
- **On a synth,** it suits a bass or a lead of one note. A little FILTER takes the fizz off a bright saw.

## What differs from the original

The sound goes through the original's circuit, calculated part by part, so it clips as those parts do. Its amplifier chip is a simpler model, set by its maker's data sheet.
Five guitar notes [recorded through a real one](https://egfxset.github.io/) of 2010 differ from ours by 1.4 to 2.4 dB on average, over all pitches and moments; the clean notes differ from it by 13 to 18.

- Ours is stereo, with one circuit for each side and the same knobs for both. The original is mono, so a wide sound stays wide here.
- The recorded pedal has a later chip than ours, which has the original's LM308. The difference is small: a little treble.
- It doesn't hiss or hum by itself.
- FILTER got its name and its direction in 1981; the first ones had a TONE knob that turned the other way.
- The lamp is ours.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- It takes 12 to 18 % of one core of an M5 Pro while something plays, because clipping needs very fine steps, and up to 38 % for loud noise. At rest it takes nothing.

[Where each value is from, and how well it fits](../../notes/drive-pc79.md).
