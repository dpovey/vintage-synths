# Fuzz-If75

A fuzz pedal for a guitar track: thick, with a lot of the octave above each note and little treble. Based on the Interfax Harmonic Percolator, a rare pedal of the 1970s of one germanium and one silicon transistor. [Steve Albini](https://sonicstate.com/news/2026/06/17/steve-albinis-rare-fuzzbox-revisited/) played one.

![Fuzz-If75's panel: a brown steel box with two knobs, a switch for the two sets of values, one for the pickup, and a foot switch with a lamp each for the diodes and for the pedal](../../demo/fuzzif75.png)

[demo/fuzzif75-guitar.m4a](../../demo/fuzzif75-guitar.m4a) is an electric guitar, 8 seconds each: chords without the pedal and then with it and HARMONICS at 40 %, through a clean amplifier; then a lead without it and with it, through an overdriven one.
[demo/fuzzif75-settings.m4a](../../demo/fuzzif75-settings.m4a) has a plucked string as it is, with the pedal as it starts, with HARMONICS at 50 %, without the diodes, and with the switch at USUAL.
Not tried in Logic yet.

## Controls

- **HARMONICS:** how much of the guitar goes into the circuit, and so how much fuzz there is.
- **BALANCE:** how loud it comes out.
- **MEASURED / USUAL:** two sets of values for the same circuit. MEASURED is an original that somebody took apart. USUAL is what copies are mostly built with: 9 dB louder for soft notes, with more octave and more fuzz.
- **LINE / PICKUP:** PICKUP puts an electric guitar's pickup before the pedal, which takes treble away, as a real guitar does. LINE leaves it out: for synths, and for a brighter, rougher fuzz. High notes played hard bring false tones there.
- **DIODES:** off, the two diodes that clip the sound are disconnected. It has more punch, but the transistors go on clipping. It is 4 dB softer with a guitar.
- **ON** is the foot switch. Off, the sound goes through unchanged.

**Put it first:** it is made for a guitar recorded straight into an audio interface.

**Are they even harmonics?** That is what the pedal is known for, and it is half true. In notes of medium loudness and up the even ones, the octave first of all, are the stronger. In soft notes the odd ones are, and the pedal never takes those away.

## What differs from the original

The sound goes through the original's circuit, calculated part by part. The maker's own drawing wasn't found: the values are those that somebody read in one original, and those of the copies. No usable recording of a real one was found, so it was only checked against its circuit.

- **How much its transistors amplify, and how much the germanium one leaks,** differ from one pedal to the next. Ours fit the voltages that a maker of copies measured in two of them. A germanium one that leaks twelve times as much and amplifies 15 times, not 26, fits them as well. At MEASURED it would make soft notes 4 to 5 dB softer, with fewer even harmonics. The leakiest that fits and that its data sheet allows would make them 9 to 10 dB softer.
- The original has two knobs, HARMONICS and BALANCE. DIODES is a change that many copies offer. The switch between two sets of values is ours, and so is LINE / PICKUP, which stands for the guitar.
- Ours comes out 6 dB louder than its circuit does, and 12 dB softer with DIODES off.
- **It makes soft sounds far louder,** as its circuit does: by 38 to 49 dB as it starts, and up to 61 with BALANCE all the way up. Hiss in the recording comes up as much. The guitar of the demo comes out 8 and 11.5 dB louder.
- **Keep what goes in under full scale.** After a sound of 1.4 times that or more, MEASURED can go quiet and then thump, about half a second to 8 seconds later. The circuit does that.
- Ours is stereo, with one circuit for each side and the same knobs for both. The original is mono, so a wide sound stays wide here.
- It doesn't hiss or hum by itself.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- With a guitar it takes 5 % of one core of an M5 Pro, and 9 % at 192 kHz. Loud noise takes two to three times as much. After the last note it goes on costing for 11 to 20 seconds at MEASURED and 5 to 7 at USUAL.

[Where each value is from, and how well it fits](../../notes/fuzz-if75.md).
