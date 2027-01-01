# Fuzz-Se73

A fuzz pedal for a guitar track, harsh and thin in the middle, with a deep low end. Based on the Shin-ei FY-2, a small Japanese pedal of the 1970s that was sold as the Companion Fuzz. [William Reid of The Jesus and Mary Chain](https://en.wikipedia.org/wiki/Shin-ei_Companion_FY-2) is said to have used one.

![Fuzz-Se73's panel: a red steel box with four knobs in a row, a switch for the pickup, and a foot switch with a lamp](../../demo/fuzzse73.png)

[demo/fuzzse73-guitar.m4a](../../demo/fuzzse73-guitar.m4a) is an electric guitar, 8 seconds each: chords without the pedal and then with it and GUITAR at 60 %, through a clean amplifier; then a lead without it and with it, through an overdriven one.
[demo/fuzzse73-settings.m4a](../../demo/fuzzse73-settings.m4a) has a plucked string as it is, with the pedal as it starts, with FUZZ at 0, with SCOOP at 0, and with the switch at LINE.
Not tried in Logic yet.

## Controls

- **VOLUME:** how loud it comes out.
- **FUZZ:** the tone of the fuzz, not how much of it there is. Up, it is sharper, with more of the note itself. Down, it is woollier.
- **SCOOP:** how much of the middle is taken out. All the way up is the original. Turned down, the middle comes back and it gets louder; at 0, turn VOLUME down a little, or a loud guitar goes over full scale.
- **GUITAR:** the volume knob of the guitar. Turned down, there is less fuzz.
- **LINE / PICKUP:** PICKUP puts an electric guitar's pickup before the pedal, which makes it much darker, as a real guitar does. LINE leaves it out: for synths, and for a brighter, rougher fuzz. Bright sounds get loud peaks there; turn VOLUME down if they are too much.
- **ON** is the foot switch. Off, the sound goes through unchanged.

**Put it first:** it is made for a guitar recorded straight into an audio interface.

## What differs from the original

The sound goes through the original's circuit, calculated part by part, with the values from a redrawn circuit diagram. The maker's own wasn't found. No usable recording of a real one was found, so it was only checked against its circuit.

- The original is quieter switched on than off. Ours comes out 10 dB louder than its circuit does, and 4 dB louder at LINE.
- The original has two knobs, VOLUME and FUZZ. SCOOP is a change that builders make to it. GUITAR and the switch stand for the guitar.
- How much its transistors amplified isn't known. Ours are in the middle of what their type has.
- Ours is stereo, with one circuit for each side and the same knobs for both. The original is mono, so a wide sound stays wide here.
- It doesn't hiss or hum by itself.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- It takes about 4 % of one core of an M5 Pro for a guitar, and up to 8 % for loud noise. At rest it takes nothing.

[Where each value is from, and how well it fits](../../notes/fuzz-se73.md).
