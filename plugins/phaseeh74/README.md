# Phase-Eh74

A phaser with a knob and a switch. Two notches move up and down through the sound together. With COLOR on, peaks stand out between them and the sweep goes further. It is based on the Electro-Harmonix Small Stone, sold from 1974, one of the pedals that Jean-Michel Jarre [names](https://www.soundonsound.com/people/jean-michel-jarre-30-years-oxygene) for the moving sounds on "Oxygène".

![Phase-Eh74's panel: a grey steel box with one knob, a small slide switch and a foot switch](../../demo/phaseeh74.png)

[demo/phaseeh74-guitar.m4a](../../demo/phaseeh74-guitar.m4a) is an electric guitar, 8 seconds each: clean chords without the pedal and then with it, at 0.5 Hz with COLOR off; then an overdriven lead the same way. The amplifier comes after the pedal.
[demo/phaseeh74-settings.m4a](../../demo/phaseeh74-settings.m4a) has a plucked string as it is, at 0.5 Hz with COLOR off and on, and at 3 Hz; then three chords as they are, and at 0.15 Hz with COLOR off and on.
Not tried in Logic yet.

## Controls

- **RATE** goes from one turn in 7.6 seconds to 19 a second. It shows the speed with COLOR off.
- **COLOR** feeds the last stage back to the input, and lets the sweep go lower and higher. It then takes longer to turn, so the speed falls to about 70 % of what RATE shows. That is how the original works.
- **ON** is the foot switch. Off, the sound goes through unchanged.

**Things to know:**

- **It is clean:** most tones at full scale gain 3 % of other harmonics or less. That suits synths and organs as well as guitars.
- **It is quieter than the sound that comes in,** by 1.6 to 2.6 dB, measured with noise. The original loses some too.
- **The sweep lingers at the bottom,** as the original's does: it spends half of each turn in the lowest third of the way.

## What differs from the original

The sound and the sweep both come from the original's circuit, calculated part by part: issue J, the version of the later 1970s, which three people drew independently. The first ones, of about 1975, had another circuit for the sweep, and aren't included.

- It hasn't been compared with a recording of a real one.
- Units differ from each other: in their chips, and in some parts from year to year.
- Ours is stereo, with both sides in the same sweep. The original is mono.
- It doesn't hiss.
- The original has no lamp.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- Switched off, the sweep goes back to where it starts. While the plug-in is on it goes on through rests, as the original's does, unless your music software stops a plug-in that has nothing to play.
- At 48 kHz it takes about 6 to 7 % of one core of an M5 Pro for a chord, and up to 13 % for loud noise. At 96 kHz that is 4 % and up to 26, at 192 kHz 7 % and up to 29.

[Where each value is from, and how well it fits](../../notes/phase-eh74.md).
