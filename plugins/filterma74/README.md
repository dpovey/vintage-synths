# Filter-Ma74

A filter for any track that moves by itself: each note opens it as far as it is loud, like a quick wah, or it jumps to a new place at each beat of a clock, by chance. It is based on the Maestro FSH-1 Filter/Sample Hold of 1974, designed by Tom Oberheim.

![Filter-Ma74's panel: a wide black box with a white frame, a foot switch between two fields of coloured bars, and a white column with two knobs and a slide switch; below the box, four small knobs](../../demo/filterma74.png)

[demo/filterma74-guitar.m4a](../../demo/filterma74-guitar.m4a) is an electric guitar, 8 seconds each: chords without the pedal and then with S/H in eighths, through a clean amplifier; then a lead without it and with FILTER, through an overdriven one.
[demo/filterma74-settings.m4a](../../demo/filterma74-settings.m4a) has a plucked string as it is, and with FILTER RANGE at 10, 30 and 60 %, the last with LEVEL turned up; then three chords as they are, with S/H at its own speed, and with S/H in eighths.
Not tried in Logic yet.

## Controls

- **MODE:**
  - **FILTER:** the filter follows how loud you play. It opens within a few hundredths of a second and falls back in about a tenth.
  - **S/H,** sample and hold: the filter jumps to a new place at each beat, and stays there until the next.
- **FILTER RANGE:** how far your playing opens the filter. Turn it down for a loud track, up for a soft one. Turned far up it also takes some of the lowest bass, as on the original; in S/H that is all it does.
- **S/H SPEED:** from 1.7 to 12 jumps a second.
- **ON** is the foot switch. Off, the sound goes through unchanged.

Below the box is what the original has inside or not at all:

- **SONG SYNC:** jumps on the beats of the song, from whole bars of four to sixteenths (T is a triplet), in place of S/H SPEED. Off at first. While the song stands still, the jumps go on at its tempo.
- **S/H SPREAD:** how far apart the jumps land. At 0 the filter stays in one place.
- **S/H MIDDLE:** where they land, low to high. With SPREAD at 0 it sets the filter by hand, from 145 Hz to 8.5 kHz.
- **LEVEL:** at −3 dB, where it starts, music at an ordinary level comes out about 2 dB softer than it went in.

**Things to know:**

- **Little is left of a sound outside the filter's peak.** Low notes get thin when it opens far. For more body, mix it with the dry track: put it on a send.
- **How loud the track is decides everything in FILTER.** Set FILTER RANGE first. A compressor before it makes all notes open it alike.
- **A note that the peak stands on gets up to 19 dB louder.** Turn LEVEL down if it clips.
- **FILTER listens to left and right added together.** What is opposite on the two sides, as some wide synth sounds are, cancels there and doesn't open it.
- **On a synth,** S/H suits long bright chords, which give it something to choose from, and FILTER a dry, short bass.

## What differs from the original

The sound goes through the original's circuit, calculated part by part, and so does what moves it. No recording of a real one with its dry sound was found, so it was only checked against its circuit.

- The original's noise comes from a transistor picked by ear, and two trimmers inside set what S/H makes of it. How they stood isn't known, so how far S/H jumps is our guess: that is why SPREAD and MIDDLE are knobs here.
- Ours is stereo. Both sides go through filters of their own that move together.
- SONG SYNC and LEVEL are ours.
- It doesn't hiss by itself, and the clock can't be heard.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- It takes about 2 % of one core of an M5 Pro for a guitar and 4 % for white noise at full scale. At rest it takes nothing.

[Where each value is from, and how well it fits](../../notes/filter-ma74.md).
