# Filter-Mu72

A filter for any track that follows how hard you play: each note sweeps it up, or down, and back. Funk bass and guitar are what it is known for. It is based on the Musitronics Mu-Tron III of 1972, designed by Mike Beigel.

![Filter-Mu72's panel: a brushed metal box with knobs for MODE, PEAK and GAIN on a blue field, slide switches for RANGE and DRIVE on a black one beside it, and a foot switch below; under the box, two small knobs](../../demo/filtermu72.png)

[demo/filtermu72-guitar.m4a](../../demo/filtermu72-guitar.m4a) is an electric guitar, 8 seconds each: chords without the pedal and then with LP, through a clean amplifier; then a lead without it and with BP, through an overdriven one.
[demo/filtermu72-settings.m4a](../../demo/filtermu72-settings.m4a) has a plucked string as it is, in BP, LP and HP, and in LP with DRIVE at DOWN; then three chords as they are, and in BP.
Not tried in Logic yet.

## Controls

- **GAIN:** how far your playing moves the filter, and how loud the sound goes through it. Start here. Turned far up, the sound distorts before the filter.
- **PEAK:** how narrow the filter is. Turned up, each sweep whistles, and the note that it passes gets much louder.
- **MODE:** what the filter keeps.
  - **LP** keeps what is below its place, and most of the body.
  - **BP** keeps only what is near it, the thinnest and the most like a voice.
  - **HP** keeps what is above it.
- **RANGE:** where it sweeps. LOW goes up to about 3 kHz, HIGH to about 7 kHz, with SWEEP where it starts.
- **DRIVE:** UP opens the filter with each note, DOWN closes it.
- **ON** is the foot switch. Off, the sound goes through unchanged.

Below the box is what the original has inside or not at all:

- **SWEEP:** how far the brightest light takes the filter. In the original this is a resistor that the maker chose for each lamp.
- **LEVEL:** at −6 dB, where it starts, music at an ordinary level comes out about as loud as it went in, with GAIN and PEAK where they start.

**Things to know:**

- **How loud the track is decides how far the filter goes.** With GAIN too low it stays shut, and too high it opens at once and stays open. Play the loudest and the softest note, and set GAIN between.
- **A compressor before it** makes all notes sweep it alike.
- **A long loud passage** holds the filter open for about a second after it ends. The original's circuit does that too.
- **Turn LEVEL down when you turn PEAK or GAIN up.** With both full up, pink noise comes out about 27 dB louder than it went in.

## What differs from the original

The sound goes through the original's circuit, calculated part by part, and so does what drives its lamp. No recording of a real one with its dry sound was found, so it was only checked against its circuit.

- **How fast the two light sensors react is an assumption.** No measurement of a pedal's was found. Ours have the resistance that their data sheet gives, and speeds in the middle of what their maker's papers leave open.
- **How far the filter goes isn't certain either:** the maker's drawing leaves the lamp's resistor open. SWEEP starts at the value found in one unit.
- **Very high up it can't howl.** With RANGE at HIGH and SWEEP past about 0.6 the filter opens above 14 kHz. There the original's chips are too slow, and a loud sound could set it howling by itself at full volume. Ours get faster there, which makes a narrow peak 1.5 to 5 dB lower.
- **With the filter open above 12 kHz, HP and BP are softer than the original's** in a project at 44.1 or 48 kHz: by 1 dB at first, and by up to 6 in HP and 4.5 in BP with the peak at 25 kHz. At 96 kHz it is under 2 dB but near the peak.
- Ours is stereo. Both sides go through filters of their own that move together.
- **The foot switch** differs in two ways:
  - Off, the original still sends the sound through GAIN, so GAIN changes how loud it is, and far up distorts it. Ours lets the sound through unchanged. You hear this the whole time it is off.
  - The original's lamp goes on following your playing while it is off. Ours starts from rest when you switch it on. You hear this only if you switch it on under a sounding note: with DRIVE at UP the filter opens within a few hundredths of a second, as at the start of a note, and with DOWN it starts open and takes some tenths of a second to close.
- LEVEL is ours, and ours doesn't hiss.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- It takes about 3 % of one core of an M5 Pro for a guitar, and up to 10 % for white noise at full scale with GAIN full up. At rest it takes nothing.

[Where each value is from, and how well it fits](../../notes/filter-mu72.md).
