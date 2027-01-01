# Phase-Se68

A phaser that throbs. A light bulb brightens and dims, and four light sensors round it move the sound: notches sweep through it, and the bass thins out as the bulb flashes. It is
based on the Shin-ei Uni-Vibe of the late 1960s, which Jimi Hendrix had at Woodstock and Robin Trower on "Bridge of Sighs".

![Phase-Se68's panel: a grey box with a black face, and a foot pedal beside it](../../demo/phasese68.png)

[demo/phasese68-guitar.m4a](../../demo/phasese68-guitar.m4a) is an electric guitar, 8 seconds each: clean chords without the pedal and then with it, in CHORUS at 1.3 Hz; then an overdriven lead the same way, at the same setting. The amplifier comes after the pedal.
[demo/phasese68-settings.m4a](../../demo/phasese68-settings.m4a) has a plucked string as it is, in CHORUS at 1.3 Hz and in VIBRATO at 4.5 Hz; then three chords as they are, and in CHORUS at the slowest speed with INTENSITY at its most.
Not tried in Logic yet.

## Controls

- **SPEED** is the foot pedal: press it down for faster, 0.87 to 7.6 pulses a second. Drag it or automate it. As on the original, less INTENSITY slows the fast end a little, by up to 7 %. It hears no MIDI itself, so a real pedal works only if your music software can give a parameter one.
- **INTENSITY** sets how far the bulb swings. Up to nearly 2 on its scale nothing moves, by our reading of the measured original. The faster the speed, the less the bulb can follow.
- **CHORUS or VIBRATO:** CHORUS mixes the moved sound with the dry one, and has the notches. VIBRATO is the moved sound alone, which wavers in pitch.
- **VOLUME** at 7.5, where it starts, is as loud as the sound that comes in. CHORUS is a little softer, because of what it cuts.
- **CANCEL** switches the bulb off, as the pedal's switch does. The sound still goes through the box, and in CHORUS a notch stays near 80 Hz, so it isn't quite the dry one: use your music software's bypass for that.

The red lamp shows that it is on, and doesn't pulse. A loud sound gets a little dirty, a soft one stays clean: turn its track down for less.

For the slow throb: CHORUS, INTENSITY near 9, SPEED near the bottom. It suits guitars, electric pianos and chords with some treble; a bass alone has little for the notches to cut.

## What differs from the original

The sound goes through the original's circuit, calculated part by part from [drawings with its values](http://www.geofex.com/Article_Folders/univibe/univtech.htm); so it distorts as those parts do. The pulse comes from its oscillator's circuit in the same way, with two parts changed: as drawn it would go no faster than 4.3 pulses a second, where a measured one reached 7.6. The range of each light sensor is that of
[one unit measured in 2019](https://ccrma.stanford.edu/~champ/files/DAFx2019_paper_31.pdf). The bulb and the sensors are a model fitted to a table and two drawings in that paper. Even so, at 2 pulses a second and INTENSITY 7 its highest notch gets up to 6.1 kHz where the real one reached 6.9.
Against [a recording of another original](https://commons.wikimedia.org/wiki/File:Original_Shin-Ei_Univibe_demo_with_Stratocaster_on_clean_amp_%28with_spring_reverb%29.ogg) at 1.4 pulses a second, the notches move much alike once INTENSITY is at 8.5 to 9.5. Its player had it at 4 to 5, so try ours higher than you would set a real one.
Faster speeds are not compared.

- Ours is stereo, with both sides in the same light. The original is mono.
- It doesn't hiss or click. The original can click as its bulb dims.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak: there it begins to distort.
- It takes about 5 % of one core of an M5 Pro for a guitar, and up to 23 % for loud noise.
- Switched off, the bulb goes back to where it starts. While the plug-in is on it pulses on through rests, as the original's does, unless your music software stops a plug-in that has nothing to play.

[Where each value is from, and how well it fits](../../notes/phase-se68.md).
