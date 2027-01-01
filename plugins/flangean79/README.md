# Flange-An79

A flanger with a very wide sweep: its delay goes from 15 milliseconds to 0.4 and back, so the whoosh runs through the whole sound, slowly at the bottom and in a rush at the top. It is based on the A/DA Flanger, first sold in 1977.

![Flange-An79's panel: a black steel box with a light plate, on it a small EVEN and ODD switch over the THRESHOLD knob and four more knobs in a row; below them the name, a lamp and a foot switch](../../demo/flangean79.png)

[demo/flangean79-guitar.m4a](../../demo/flangean79-guitar.m4a) is an electric guitar, 8 seconds each: clean chords without the pedal and then with the whole sweep once in 5 seconds; then an overdriven lead the same way, with more ENHANCE. The amplifier comes after the pedal.
[demo/flangean79-settings.m4a](../../demo/flangean79-settings.m4a) has a plucked string as it is, with the whole sweep at EVEN, the same at ODD, and with the sweep stopped; then three chords as they are, with the whole sweep and much ENHANCE, and with a chorus.
Not tried in Logic yet.

## Controls

- **MANUAL:** where the sound stands when the sweep is off: down is low and hollow, up is high and thin. With RANGE all the way up it does nothing.
- **RANGE:** how much of the delay the sweep decides, and how much MANUAL. All the way down nothing moves. All the way up the sweep goes the whole way.
- **SPEED:** from once in 25 seconds to 10 times a second. The fastest sweeps don't go quite as far.
- **ENHANCE:** how much of the sound goes round again. Up it whistles and rings; it doesn't howl by itself.
- **HARMONICS:** at EVEN the delayed sound comes back as it was, full and bright. At ODD it comes back upside down, hollow and with less bass.
- **THRESHOLD:** below it the delayed sound is shut off, and only the clean one is left. All the way up it only shuts in near silence; further down the effect ends with the note.
- **ON** is the foot switch. Off, the sound goes through unchanged.

**Settings to start from,** read off the knobs' pictures in the original's manual, the speeds roughly. EVEN and ODD are as we read a small drawn switch, so try both:

| | HARMONICS | MANUAL | RANGE | SPEED | ENHANCE |
|---|---|---|---|---|---|
| The whole sweep | EVEN | | 100 % | 0.3 Hz | 85 % |
| Standing still | either | to taste | 0 % | | 90 % |
| Chorus | ODD | 37 % | 37 % | 0.1 to 0.8 Hz | 0 % |
| Vibrato | EVEN | 83 % | 5 % | 0.8 to 2 Hz | 50 % |
| Slow rotating speaker; faster for the fast one | EVEN | 72 % | 33 % | 0.8 Hz | 33 % |

**Things to know:**

- **It needs something to work on.** Chords, distortion, noise and cymbals show the sweep; a single soft note hardly does. On a guitar, put it after a distortion pedal for the strongest effect.
- **A foot pedal moves MANUAL,** as in the original's CONTROL socket: over MIDI, by controller 4 or 11 on any channel. Turn RANGE down for it. Where your music software sends an effect no MIDI, give the pedal the parameter Manual instead.
- **Turn ENHANCE up with care:** noise comes out 3.5 dB quieter than it went in with it down, 2 dB quieter at half, and 7 to 8.5 dB louder all the way up. A bass note at full scale can come out at twice full scale (+6 dB) with it at half, and at three times (+9.5 dB) all the way up.
- **Very high notes near full scale,** from about 7 kHz up, bring back lower tones that the original hasn't got, about 30 dB quieter than the note. If you hear them, turn the sound that goes in down: at a third of full scale they are gone.
- **For vibrato** the clean sound stays in, as in the original.

## What differs from the original

The sound goes through the original's circuit, calculated part by part, from its maker's drawing of revision 3. Its delay chip is a model, set by the chip's data sheet.

- **The top of the sweep is partly a guess.** The chip runs there more than six times as fast as its data sheet allows, and three times as fast as the sheet's curves go. We assume that the delayed sound gets 7 dB quieter on the way up there, and that it keeps its treble. A real one may lose less loudness, which would make the notches deeper, or more treble.
- The maker's drawing has no values. Most are a builder's, chosen because with them the clean sound comes closest to what the maker says.
- It hasn't been compared with a recording of a real one.
- Ours is stereo, with both sides swept together. The original is mono.
- It doesn't hiss. The original does, and its THRESHOLD is there to hide that.
- The original was adjusted inside by hand, one by one. Ours is set as its maker's calibration sheet says.
- The lamp is ours.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- It takes up to 12 % of one core of an M5 Pro for a chord with the whole sweep, 18 % with the delay held at its shortest, and 36 % for loud noise there, at 48 kHz.

[Where each value is from, and how well it fits](../../notes/flange-an79.md).
